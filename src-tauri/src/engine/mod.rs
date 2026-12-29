// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What Folio asks of a game, whichever engine it was made with.
//!
//! An [`Engine`] opens a game's archives. The [`Game`] it returns says what each file is, and its [`Reader`] reads them. A
//! folder beside this file holds each engine, and nothing outside of it names the engine or the library that reads it.
//! [`presets`] lists the ways to open a game that a person can choose.

mod presets;
mod unity;
mod unreal;

pub use presets::{preset, Preset, PRESETS};
#[cfg(test)]
pub use unreal::Packages;
pub use urtext_unreal::files::safe_path;

use crate::assets::buffers::Buffers;
use crate::assets::document::Document;
use crate::assets::look::Look;
use crate::assets::material::Parameters;
use crate::assets::model::{Bone, Model};
use crate::assets::motion::{Motion, Rig};
use crate::assets::texture::{Levels, Texture};
use crate::assets::Import;
use crate::catalogue::{Listing, Naming};
use crate::kind::Kind;
use anyhow::Result;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

/// What a person is told of a file that no archive holds.
pub const NOT_MOUNTED: &str = "This file is not in the open archives.";

/// What a profile says about a game's files.
#[derive(Clone, Copy)]
pub struct Given<'a> {
    pub folders: &'a [String],
    /// The path of the file with the game's keys, or empty.
    pub keyfile: &'a str,
    /// The path of the file that says how the game's objects are laid out, or empty.
    pub mappings: &'a str,
    /// A folder of Folio's own to keep in what takes long to find out, if there is one.
    pub kept: Option<&'a Path>,
}

pub trait Engine: Send + Sync {
    /// Opens the archives in the folders of `given`, on every core. One that cannot be opened is among those returned.
    fn open(&'static self, given: &Given) -> Result<Opened>;
}

/// A game that was opened.
pub struct Opened {
    pub game: Box<dyn Game>,
    /// Every archive that was found, those that opened in the order in which each replaces the files of those before.
    pub archives: Vec<Archive>,
}

pub struct Archive {
    pub folder: String,
    pub name: String,
    pub bytes: Option<u64>,
    /// The files in it, or why it is not open.
    pub held: Result<Listing, Closed>,
}

#[derive(Debug)]
pub enum Closed {
    /// It needs a key that the key file lacks.
    Locked,
    /// It cannot be read, and why.
    Failed(String),
}

/// The files of an open game, or of one of its archives alone. Paths have forward slashes and compare without regard to case.
pub trait Game: Send + Sync {
    /// How the game names its files.
    fn naming(&self) -> &'static dyn Naming;

    /// Whether there is a file at `path`. A patch can remove one that an archive holds.
    fn holds(&self, path: &str) -> bool;

    /// Returns the path of the file that the engine calls `name`, if the game has it.
    fn named(&self, name: &str) -> Option<String>;

    /// Opens one archive by itself, by its number among those that opened.
    fn alone(&self, archive: usize) -> Result<Arc<dyn Game>>;

    /// Returns what one thread reads the files with. It keeps its memory from one file to the next.
    fn reader(&self) -> Box<dyn Reader + '_>;
}

/// Reads the files of a [`Game`]. Every method fails for a path that the game does not hold. Where a setting of the game may
/// help, the error says so first.
///
/// An asset is a file that [`Naming::is_asset`] says the engine made. Only its bytes can be asked of any other.
pub trait Reader {
    /// The kind of an asset.
    fn kind(&mut self, path: &str) -> Result<Kind>;

    /// The class of an asset's main object, by the engine's name.
    fn class(&mut self, path: &str) -> Result<Option<String>>;

    /// Hands the bytes of the file at `path` to `read`, which is an asset, one of the files it is [stored
    /// in](Naming::stored) or any other. Returns whether there is one.
    fn bytes(&mut self, path: &str, read: &mut dyn FnMut(&mut dyn Bytes) -> Result<()>) -> Result<bool>;

    /// Returns how many bytes [`Reader::bytes`] hands over, or `None` if there is no such file.
    fn size(&mut self, path: &str) -> Result<Option<u64>>;

    /// Hands a texture to `read`, which asks for the pixels it needs.
    fn texture(&mut self, path: &str, read: ReadTexture<'_>) -> Result<()>;

    /// Reads the most detailed level of a mesh or of the meshes of a whole model. Fails for one without triangles.
    fn model(&mut self, path: &str) -> Result<Model>;

    /// Returns the buffers of each mesh of a model, those of its places alone if the engine packs the others anew.
    fn buffers(&mut self, path: &str) -> Result<Vec<Buffers>>;

    /// Returns the bones of a model without its vertices.
    fn bones(&mut self, path: &str) -> Result<Vec<Bone>>;

    /// Returns the look of the material that the engine calls `name`.
    fn look(&mut self, name: &str) -> Look;

    fn material(&mut self, path: &str) -> Result<Parameters>;

    /// Returns every object of an asset with its properties.
    fn document(&mut self, path: &str) -> Result<Document>;

    /// Returns the same as JSON.
    fn json(&mut self, path: &str) -> Result<Vec<u8>>;

    /// Returns what an asset refers to in other files.
    fn uses(&mut self, path: &str) -> Result<Vec<Import>>;

    /// Returns the skeleton that a model or an animation was made for, or `None` for a file that is neither.
    fn rig(&mut self, path: &str) -> Result<Option<Rig>>;

    /// Poses the `bones` of a model by some `samples` of the animation at `path`. Samples past its end are left out.
    fn motion(&mut self, path: &str, bones: &[Bone], samples: Range<usize>) -> Result<Motion>;
}

/// What is done with a texture.
pub type ReadTexture<'a> = &'a mut dyn FnMut(&Texture, &mut dyn Levels) -> Result<()>;

/// Bytes that are read a part at a time.
pub trait Bytes {
    fn len(&self) -> u64;

    /// Reads `len` bytes from offset `at` into `out`, in place of what it holds.
    fn range(&mut self, at: u64, len: usize, out: &mut Vec<u8>) -> Result<()>;
}

/// Returns the bytes of a file with every part of it. One that cannot be read counts for nothing.
pub fn size(game: &dyn Game, path: &str, reader: &mut dyn Reader) -> u64 {
    let stored = game.naming().stored(path).into_iter();
    stored.filter_map(|(_, path)| reader.size(&path).ok().flatten()).sum()
}
