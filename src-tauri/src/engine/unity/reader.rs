// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads the assets of a game, for one thread.

use super::classes::{self, APART, GAME_OBJECT, TEXT};
use super::hand::Hand;
use super::{document, json};
use crate::assets::buffers::Buffers;
use crate::assets::document::Document;
use crate::assets::look::Look;
use crate::assets::material::Parameters;
use crate::assets::model::{Bone, Model};
use crate::assets::motion::{Motion, Rig};
use crate::assets::{Import, Link};
use crate::catalogue::Naming;
use crate::engine::{Bytes, ReadTexture, Reader};
use crate::fault::Fault;
use crate::kind::Kind;
use anyhow::{Context, Result};
use std::collections::{BTreeSet, HashSet};
use std::ops::Range;
use urtext_unity::assets::Data;
use urtext_unity::{AnimationClip, Mesh, Opened, Struct, Texture, Value};

/// The most references of one asset that it is said to use.
const USED: usize = 100_000;

impl Hand<'_> {
    /// Adds the path of every asset that `fields` refer to.
    fn used(&mut self, from: &Opened, fields: &Struct, found: &mut BTreeSet<String>) {
        let mut met = HashSet::new();
        document::references(fields, &mut |to| {
            if met.len() < USED {
                met.insert(to);
            }
        });
        found.extend(met.into_iter().filter_map(|to| self.path(from, to)));
    }
}

/// Bytes that are in memory.
struct Whole<'a>(&'a [u8]);

impl Bytes for Whole<'_> {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }

    fn range(&mut self, at: u64, len: usize, out: &mut Vec<u8>) -> Result<()> {
        let held = usize::try_from(at).ok().and_then(|at| self.0.get(at..at.checked_add(len)?));
        out.clear();
        out.extend(held.context(Fault::DamagedFile)?);
        Ok(())
    }
}

/// Bytes that lie in another file of the game.
struct Apart<'a, 'g> {
    hand: &'a mut Hand<'g>,
    from: &'a Opened,
    path: &'a str,
    range: Range<u64>,
}

impl Bytes for Apart<'_, '_> {
    fn len(&self) -> u64 {
        self.range.end.saturating_sub(self.range.start)
    }

    fn range(&mut self, at: u64, len: usize, out: &mut Vec<u8>) -> Result<()> {
        let start = self.range.start.saturating_add(at);
        let range = start..start.saturating_add(len as u64).min(self.range.end);
        Ok(self.hand.game.held.files.stream(self.from, self.path, range, &mut self.hand.worker, out)?)
    }
}

/// Returns where an asset keeps its largest part, if it is of a class that has one.
fn data<'v>(fields: &Struct<'v>) -> Result<Option<Data<'v>>> {
    if let Some(texture) = Texture::read(fields)? {
        return Ok(Some(texture.data));
    }
    if let Some(mesh) = Mesh::read(fields)? {
        return Ok(Some(mesh.data));
    }
    Ok(AnimationClip::read(fields)?.map(|clip| clip.data))
}

impl Reader for Hand<'_> {
    fn kind(&mut self, path: &str) -> Result<Kind> {
        if let Some(kind) = classes::Assets.kind(path) {
            return Ok(kind);
        }
        let (_, file, id) = self.opened(path)?;
        Ok(if self.is_model(&file, id)? { Kind::Mesh } else { Kind::Package })
    }

    fn class(&mut self, path: &str) -> Result<Option<String>> {
        let class = self.game.asset(path).context(Fault::NotFound)?.class;
        Ok(Some(classes::name(class).into_owned()))
    }

    fn bytes(&mut self, path: &str, read: &mut dyn FnMut(&mut dyn Bytes) -> Result<()>) -> Result<bool> {
        if let Some(path) = path.strip_suffix(APART) {
            let object = self.object(path)?;
            let fields = object.loaded.fields()?;
            let Some(Data::Streamed { path, range }) = data(&fields)? else { return Ok(false) };
            read(&mut Apart { hand: self, from: &object.file, path, range })?;
            return Ok(true);
        }
        if self.game.asset(path).is_none() {
            return Ok(false);
        }
        let object = self.object(path)?;
        if object.class == TEXT {
            match object.loaded.fields()?.get("m_Script") {
                Some(Value::Text(text)) => read(&mut Whole(text.as_bytes()))?,
                Some(Value::Bytes(bytes)) => read(&mut Whole(bytes))?,
                _ => read(&mut Whole(&[]))?,
            }
            return Ok(true);
        }
        read(&mut Whole(&object.loaded.bytes))?;
        Ok(true)
    }

    /// Reads an asset only to find out about what it keeps apart, or that is a text in it.
    fn size(&mut self, path: &str) -> Result<Option<u64>> {
        if let Some(path) = path.strip_suffix(APART) {
            let object = self.object(path)?;
            let fields = object.loaded.fields()?;
            return Ok(match data(&fields)? {
                Some(Data::Streamed { range, .. }) => Some(range.end.saturating_sub(range.start)),
                _ => None,
            });
        }
        if path.ends_with(".TextAsset") {
            let mut size = None;
            self.bytes(path, &mut |held| {
                size = Some(held.len());
                Ok(())
            })?;
            return Ok(size);
        }
        let (_, file, id) = self.opened(path)?;
        Ok(file.file().find(id).map(|object| object.size.into()))
    }

    fn texture(&mut self, path: &str, read: ReadTexture<'_>) -> Result<()> {
        self.pixels(path, read)
    }

    fn model(&mut self, path: &str) -> Result<Model> {
        self.modelled(path)
    }

    fn buffers(&mut self, path: &str) -> Result<Vec<Buffers>> {
        self.streams(path)
    }

    fn bones(&mut self, path: &str) -> Result<Vec<Bone>> {
        self.joints(path)
    }

    fn look(&mut self, name: &str) -> Look {
        self.look_of(name).unwrap_or_default()
    }

    fn material(&mut self, path: &str) -> Result<Parameters> {
        self.parameters(path)
    }

    fn document(&mut self, path: &str) -> Result<Document> {
        let object = self.object(path)?;
        document::read(self, &object)
    }

    fn json(&mut self, path: &str) -> Result<Vec<u8>> {
        let object = self.object(path)?;
        json::written(self, &object)
    }

    /// For an object of a scene, these are what its components and those of the objects in it refer to.
    fn uses(&mut self, path: &str) -> Result<Vec<Import>> {
        let object = self.object(path)?;
        let mut found = BTreeSet::new();
        if object.class == GAME_OBJECT {
            for (file, id) in self.components(&object.file, object.id)? {
                // Folio may not know how a script of the game is stored.
                let Ok(loaded) = self.load(&file, id) else { continue };
                if let Ok(fields) = loaded.fields() {
                    self.used(&file, &fields, &mut found);
                }
            }
        } else {
            self.used(&object.file, &object.loaded.fields()?, &mut found);
        }
        found.remove(path);
        let class = |path: &str| path.rsplit_once('.').map(|(_, class)| class.to_owned());
        let import = |path: String| Import { class: class(&path), link: Link { name: path.clone(), path: Some(path) } };
        Ok(found.into_iter().map(import).collect())
    }

    fn rig(&mut self, path: &str) -> Result<Option<Rig>> {
        self.rig_of(path)
    }

    fn motion(&mut self, path: &str, bones: &[Bone], samples: Range<usize>) -> Result<Motion> {
        self.play(path, bones, samples)
    }
}
