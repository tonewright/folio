// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What the interface shows of a file. Each view reads only what it needs, when a person asks for it.

mod bytes;
mod document;
mod material;
mod model;
mod picture;
mod properties;
mod text;

pub use document::Id;
pub use material::Parameters;
pub use properties::{Columns, Nodes, Rows};

use crate::advice::told;
use crate::kept::Kept;
use crate::kind::Kind;
use crate::library::{opened, File, Library, Link, Source};
use crate::names::{extension, is_package, stored};
use anyhow::Result;
use document::Document;
use serde::Serialize;
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::names::package_stem;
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

/// An object that a package imports.
#[derive(Debug, Serialize)]
pub struct Import {
    pub class: Option<String>,
    #[serde(flatten)]
    pub link: Link,
}

/// Shows the files of an open game.
pub struct Viewer {
    pub library: Library,
    /// The package whose properties were last read, as they are asked for a page at a time.
    documents: Kept<File, Document>,
}

impl Viewer {
    pub fn new(library: Library) -> Self {
        Self { library, documents: Kept::default() }
    }

    pub fn about(&self, file: &File) -> Result<About> {
        let (holders, archive) = self.library.holders(file)?;
        let source = self.library.source(file)?;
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
        for (part, path) in stored(&file.path) {
            if let Some(member) = source.files().member(&path, &mut reader)? {
                let name = if part.is_empty() { format!(".{}", extension(&path)) } else { part.into() };
                about.parts.push(Part { name, size: member.len() });
            }
        }
        match is_package(&file.path) {
            true => {
                if let Err(why) = package(&source, &file.path, &mut about) {
                    about.kind = Kind::Package;
                    about.problem = Some(told(&why));
                }
            }
            false => {
                about.kind = self.kind(file, about.kind)?;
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
        self.library.package(file, |loaded| {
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
                    None => found.push(Import { class, link: self.library.link(&package) }),
                }
            }
            found.sort_by(|a, b| a.link.name.cmp(&b.link.name));
            Ok(found)
        })
    }
}

fn package(game: &Game<OnDisk>, path: &str, about: &mut About) -> Result<()> {
    let mut worker = Worker::default();
    let opened = opened(game, path, &mut worker)?;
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
