// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What the interface shows of a file. Each view reads only what it needs, when a person asks for it.

pub mod bytes;
pub mod look;
pub mod material;
pub mod mesh;
pub mod properties;
pub mod text;
pub mod texture;

use crate::catalogue::{extension, is_package, package_stem, PARTS};
use crate::kind::Kind;
use crate::library::{File, Library, Source};
use anyhow::{Context, Result};
use serde::Serialize;
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::{Export, Game, OnDisk, Reference, Worker};

/// A way to look at a file. The interface has a tab for each, in `src/viewer/views.js`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    Picture,
    Model,
    Material,
    Table,
    Image,
    Text,
    Properties,
    Uses,
    Bytes,
}

/// What is known of a file before any view of it is read.
#[derive(Debug, Serialize)]
pub struct About {
    pub kind: Kind,
    /// The class of a package's main object.
    pub class: Option<String>,
    /// The archive the file is read from.
    pub archive: usize,
    /// Every archive that holds the file, in the order they were mounted.
    pub holders: Vec<usize>,
    /// Whether this is the file as the game sees it, neither replaced nor removed by a patch.
    pub current: bool,
    /// The files that hold it: itself, then the others of a package.
    pub parts: Vec<Part>,
    pub views: Vec<View>,
    /// Why nothing but its bytes can be shown.
    pub problem: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Part {
    /// The extension, with its dot.
    pub name: String,
    pub size: u64,
}

/// A package that a file refers to.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Link {
    /// The name that the engine has for the package.
    pub name: String,
    /// Where the package is mounted, if it is.
    pub path: Option<String>,
}

/// An object that a package imports.
#[derive(Debug, Serialize)]
pub struct Import {
    pub class: Option<String>,
    #[serde(flatten)]
    pub link: Link,
}

impl Library {
    pub(crate) fn link(&self, name: &str) -> Link {
        Link { name: name.into(), path: self.game().files().package_named(name).map(str::to_owned) }
    }

    /// Returns the package that `reference` names, or `None` if it names an object of the package itself.
    pub(crate) fn linked(&self, reference: &Reference) -> Option<Link> {
        match reference {
            Reference::Imported { package, .. } => Some(self.link(package)),
            _ => None,
        }
    }

    pub fn about(&self, file: &File) -> Result<About> {
        let (holders, archive) = self.holders(file)?;
        let source = self.source(file)?;
        let mut reader = Reader::default();
        let mut about = About {
            kind: Kind::of_path(&file.path),
            class: None,
            archive,
            current: matches!(source, Source::Game(_)),
            holders,
            parts: Vec::new(),
            views: Vec::new(),
            problem: None,
        };
        let mut paths = vec![(format!(".{}", extension(&file.path)), file.path.clone())];
        if let Some(stem) = package_stem(&file.path) {
            paths.extend(PARTS.map(|part| (part.into(), format!("{stem}{part}"))));
        }
        for (name, path) in paths {
            if let Some(member) = source.files().member(&path, &mut reader)? {
                about.parts.push(Part { name, size: member.len() });
            }
        }
        match is_package(&file.path) {
            true => {
                if let Err(why) = package(&source, &file.path, &mut about) {
                    about.kind = Kind::Package;
                    about.problem = Some(format!("{why:#}"));
                }
            }
            false => {
                about.kind = text::kind(&source, &file.path, about.kind)?;
                about.views.extend(match about.kind {
                    Kind::Image => Some(View::Image),
                    Kind::Text => Some(View::Text),
                    _ => None,
                });
            }
        }
        about.views.push(View::Bytes);
        Ok(about)
    }

    /// Returns every package that a package imports from, but the engine's own classes, which no file holds.
    pub fn uses(&self, file: &File) -> Result<Vec<Import>> {
        let source = self.source(file)?;
        let mut worker = Worker::default();
        let loaded = source.package(&file.path, &mut worker)?.context("This file is not mounted.")?.load()?;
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
                None => found.push(Import { class, link: self.link(&package) }),
            }
        }
        found.sort_by(|a, b| a.link.name.cmp(&b.link.name));
        Ok(found)
    }

    /// Reads a small picture of a file, or only its kind if it is not a texture.
    pub fn thumbnail(&self, file: &File) -> Result<Vec<u8>> {
        match is_package(&file.path) {
            true => texture::thumbnail(&*self.source(file)?, &file.path),
            false => crate::packet::packet(&texture::Thumbnail::of(Kind::of_path(&file.path)), &[]),
        }
    }
}

fn package(game: &Game<OnDisk>, path: &str, about: &mut About) -> Result<()> {
    let mut worker = Worker::default();
    let opened = game.package(path, &mut worker)?.context("This file is not mounted.")?;
    let header = &opened.header;
    about.kind = Kind::of_package(header);
    let stem = package_stem(path).map(|stem| stem.rsplit('/').next().unwrap_or(stem)).unwrap_or_default();
    let named = |export: &&Export| header.spelled(export.name).eq_ignore_ascii_case(stem);
    let main = Kind::asset(header).map(|(_, export)| export).or_else(|| header.exports().iter().find(named));
    let class = |export| header.class(export);
    about.class = main.and_then(class).or_else(|| header.exports().iter().find_map(class)).map(str::to_owned);
    about.views.extend(match about.kind {
        Kind::Texture => Some(View::Picture),
        Kind::Mesh => Some(View::Model),
        Kind::Material => Some(View::Material),
        Kind::Table => Some(View::Table),
        _ => None,
    });
    about.views.extend([View::Properties, View::Uses]);
    Ok(())
}
