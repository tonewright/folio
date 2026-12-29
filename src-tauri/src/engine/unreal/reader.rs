// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads the packages of a game, for one thread.

use super::hand::Hand;
use super::{document, json, model, naming};
use crate::assets::buffers::{Buffers, Holds};
use crate::assets::document::Document;
use crate::assets::look::Look;
use crate::assets::material::Parameters;
use crate::assets::model::{Bone, Model};
use crate::assets::motion::{Motion, Rig};
use crate::assets::texture::{Levels, Texture};
use crate::assets::Import;
use crate::engine::{Bytes, ReadTexture, Reader};
use crate::fault::Fault;
use crate::kind::Kind;
use crate::names::file_name;
use anyhow::{Context, Result};
use std::borrow::Cow;
use std::ops::Range;
use urtext_unreal::assets::{Level, Place};
use urtext_unreal::files::Ranges;
use urtext_unreal::names::package_stem;
use urtext_unreal::{ReadAt, Reference, Streams};

struct Member<R>(R);

impl<R: Ranges> Bytes for Member<R> {
    fn len(&self) -> u64 {
        self.0.len()
    }

    fn range(&mut self, at: u64, len: usize, out: &mut Vec<u8>) -> Result<()> {
        Ok(self.0.range(at, len, out)?)
    }
}

struct Pixels<'a, 'w, S>(&'a mut Streams<'w, S>, &'a [Level]);

impl<S: ReadAt> Levels for Pixels<'_, '_, S> {
    fn pixels(&mut self, level: usize) -> Result<Option<Cow<'_, [u8]>>> {
        Ok(self.0.pixels(&self.1[level])?.map(Cow::Borrowed))
    }
}

impl Reader for Hand<'_> {
    fn kind(&mut self, path: &str) -> Result<Kind> {
        self.opened(path, |opened| Ok(naming::kind(opened.header())))
    }

    fn class(&mut self, path: &str) -> Result<Option<String>> {
        self.opened(path, |opened| {
            let header = opened.header();
            let stem = package_stem(path).map(file_name).unwrap_or_default();
            let mut exports = header.exports().iter();
            let named = || exports.find(|export| header.spelled(export.name).eq_ignore_ascii_case(stem));
            let main = naming::main(header).map(|(_, export)| export).or_else(named);
            let class = |export| header.class(export);
            Ok(main.and_then(class).or_else(|| header.exports().iter().find_map(class)).map(str::to_owned))
        })
    }

    fn bytes(&mut self, path: &str, read: &mut dyn FnMut(&mut dyn Bytes) -> Result<()>) -> Result<bool> {
        let Some(member) = self.game.files.files().member(path, &mut self.reader)? else { return Ok(false) };
        read(&mut Member(member))?;
        Ok(true)
    }

    fn size(&mut self, path: &str) -> Result<Option<u64>> {
        Ok(self.game.files.files().member(path, &mut self.reader)?.map(|member| member.len()))
    }

    fn texture(&mut self, path: &str, read: ReadTexture<'_>) -> Result<()> {
        self.loaded(path, |loaded| {
            let held = loaded.package.find(urtext_unreal::Texture::read)?.context(Fault::NotATexture)?;
            // What streams in later lies in a file of its own.
            let in_package = |level: &Level| matches!(level.place, Place::Uexp(..));
            let texture = Texture {
                dxgi: held.dxgi(),
                srgb: held.srgb,
                levels: held.levels.iter().map(|level| (level.width, level.height)).collect(),
                resident: held.levels.iter().position(in_package).unwrap_or(held.levels.len().saturating_sub(1)),
                converted: false,
                lowest_first: false,
                format: held.format,
            };
            read(&texture, &mut Pixels(&mut loaded.streams, &held.levels))
        })
    }

    fn model(&mut self, path: &str) -> Result<Model> {
        self.loaded(path, model::read)
    }

    fn buffers(&mut self, path: &str) -> Result<Vec<Buffers>> {
        let model = self.model(path)?;
        let places = model.positions.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        Ok(vec![Buffers {
            name: file_name(package_stem(path).unwrap_or(path)).into(),
            moved: !model.bones.is_empty(),
            all: vec![(Holds::Position, places)],
        }])
    }

    fn bones(&mut self, path: &str) -> Result<Vec<Bone>> {
        self.loaded(path, model::bones)
    }

    fn look(&mut self, name: &str) -> Look {
        self.look_of(name)
    }

    fn material(&mut self, path: &str) -> Result<Parameters> {
        self.parameters(path)
    }

    fn document(&mut self, path: &str) -> Result<Document> {
        self.loaded(path, |loaded| document::read(&loaded.package))
    }

    fn json(&mut self, path: &str) -> Result<Vec<u8>> {
        self.loaded(path, |loaded| json::written(&loaded.package))
    }

    /// The engine's own classes are left out, as no file holds them.
    fn uses(&mut self, path: &str) -> Result<Vec<Import>> {
        let names = self.names();
        self.loaded(path, |loaded| {
            let mut found: Vec<Import> = Vec::new();
            for import in loaded.package.header().imports() {
                let Reference::Imported { class, package, .. } = import else { continue };
                // An import can also name a package itself, after which it names what is used of it.
                let class = class.filter(|class| class != "Package").map(String::from);
                if package.starts_with("/Script/") {
                    continue;
                }
                match found.iter_mut().find(|held| held.link.name == package) {
                    Some(held) => held.class = held.class.take().or(class),
                    None => found.push(Import { class, link: names.link(&package) }),
                }
            }
            Ok(found)
        })
    }

    fn rig(&mut self, path: &str) -> Result<Option<Rig>> {
        self.rig_of(path)
    }

    fn motion(&mut self, path: &str, bones: &[Bone], samples: Range<usize>) -> Result<Motion> {
        self.play(path, bones, samples)
    }
}
