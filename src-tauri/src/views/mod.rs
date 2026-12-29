// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What the interface shows of a file. Each view reads only what it needs, when a person asks for it.

mod bytes;
mod geometry;
mod model;
mod motion;
mod picture;
mod properties;
mod text;

pub use properties::{Columns, Nodes, Rows};

use crate::assets::document::Document;
use crate::assets::material::Parameters;
use crate::assets::model::Bone;
use crate::assets::Import;
use crate::catalogue::Naming;
use crate::engine::Reader;
use crate::fault::Failure;
use crate::kept::Kept;
use crate::kind::Kind;
use crate::library::{File, Library, Source};
use crate::names::file_name;
use anyhow::Result;
use serde::Serialize;

/// A way to look at a file. The interface has a tab for each, in `src/viewer/views.js`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    Picture,
    Model,
    Animation,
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
    /// The class of an asset's main object.
    pub class: Option<String>,
    /// The archive the file is read from.
    pub archive: usize,
    /// Every archive that holds the file, in the order they were mounted.
    pub holders: Vec<usize>,
    /// Whether this is the file as the game sees it, neither replaced nor removed by a patch.
    pub current: bool,
    /// The files that hold it: itself, then the others of an asset.
    pub parts: Vec<Part>,
    pub views: Vec<View>,
    /// Why nothing but its bytes can be shown.
    pub problem: Option<Failure>,
}

#[derive(Debug, Serialize)]
pub struct Part {
    /// The end of its name, with its dot.
    pub name: String,
    pub size: u64,
}

/// Shows the files of an open game.
pub struct Viewer {
    pub library: Library,
    /// The asset whose properties were last read, as they are asked for a page at a time.
    documents: Kept<File, Document>,
    /// The bones of the model that was last posed.
    bones: Kept<File, Vec<Bone>>,
}

impl Viewer {
    pub fn new(library: Library) -> Self {
        Self { library, documents: Kept::default(), bones: Kept::default() }
    }

    pub fn about(&self, file: &File) -> Result<About> {
        let (holders, archive) = self.library.holders(file)?;
        let source = self.library.source(file)?;
        let mut reader = source.reader();
        let naming = self.library.naming();
        let mut about = About {
            kind: naming.kind(&file.path).unwrap_or(Kind::Package),
            class: None,
            archive,
            current: matches!(source, Source::Game(_)),
            holders,
            parts: Vec::new(),
            views: Vec::new(),
            problem: None,
        };
        for (name, path) in stored(naming, &file.path) {
            // One that cannot be read is told of below.
            about.parts.extend(reader.size(&path).ok().flatten().map(|size| Part { name, size }));
        }
        if naming.is_asset(&file.path) {
            if let Err(why) = asset(&mut *reader, &file.path, &mut about) {
                about.kind = Kind::Package;
                about.problem = Some(why.into());
            }
        } else {
            about.kind = self.kind(file, about.kind)?;
            about.views.extend(match about.kind {
                Kind::Image => Some(View::Image),
                Kind::Text => Some(View::Text),
                _ => None,
            });
        }
        about.views.push(View::Bytes);
        Ok(about)
    }

    /// Returns what an asset refers to in other files, by name.
    pub fn uses(&self, file: &File) -> Result<Vec<Import>> {
        let mut found = self.library.asset(file, |reader, path| reader.uses(path))?;
        found.sort_by(|a, b| a.link.name.cmp(&b.link.name));
        Ok(found)
    }

    pub fn material(&self, file: &File) -> Result<Parameters> {
        self.library.asset(file, |reader, path| reader.material(path))
    }
}

/// Returns the files that `path` is stored in, itself first, each with the name of its [`Part`] and its path.
fn stored(naming: &dyn Naming, path: &str) -> Vec<(String, String)> {
    let own = file_name(path);
    let own = own.rfind('.').map_or("", |dot| &own[dot..]);
    let named = |(end, path): (&str, String)| (if end.is_empty() { own } else { end }.to_owned(), path);
    naming.stored(path).into_iter().map(named).collect()
}

fn asset(reader: &mut dyn Reader, path: &str, about: &mut About) -> Result<()> {
    about.kind = reader.kind(path)?;
    about.class = reader.class(path)?;
    about.views.extend(match about.kind {
        Kind::Texture => Some(View::Picture),
        Kind::Mesh => Some(View::Model),
        Kind::Animation => Some(View::Animation),
        Kind::Material => Some(View::Material),
        Kind::Table => Some(View::Table),
        Kind::Text => Some(View::Text),
        _ => None,
    });
    about.views.extend([View::Properties, View::Uses]);
    Ok(())
}
