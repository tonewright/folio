// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What one thread reads the packages of a game with.

use super::{Files, Opening};
use crate::assets::Link;
use crate::engine::NOT_MOUNTED;
use anyhow::{anyhow, Context, Error, Result};
use urtext_unreal::files;
use urtext_unreal::{Loaded, OnDisk, Opened, Reference, Refused, Worker};

const MAPPINGS: &str = "Choose the property mappings (.usmap) for this version in the game’s settings";
const PRESET: &str = "Try another engine preset in the game’s settings";

pub struct Hand<'g> {
    pub game: &'g Opening,
    worker: Worker,
    pub reader: files::Reader,
}

/// Looks up what an engine's name leads to.
#[derive(Clone, Copy)]
pub struct Names<'g>(&'g Files);

impl Names<'_> {
    pub fn link(&self, name: &str) -> Link {
        Link { name: name.into(), path: self.0.files().package_named(name).map(str::to_owned) }
    }

    /// Returns the package that `reference` names, or `None` if it names an object of the package itself.
    pub fn linked(&self, reference: &Reference) -> Option<Link> {
        match reference {
            Reference::Imported { package, .. } => Some(self.link(package)),
            _ => None,
        }
    }
}

type Read<'w> = Loaded<'w, OnDisk>;

impl<'g> Hand<'g> {
    pub fn new(game: &'g Opening) -> Self {
        Self { game, worker: Worker::default(), reader: files::Reader::default() }
    }

    pub fn names(&self) -> Names<'g> {
        Names(&self.game.whole)
    }

    /// Returns what `read` makes of a package whose header is read.
    pub fn opened<T>(&mut self, path: &str, read: impl FnOnce(&mut Opened<'_, OnDisk>) -> Result<T>) -> Result<T> {
        let opened = self.game.files.package(path, &mut self.worker);
        let mut opened = opened.map_err(|why| advised(why.into()))?.context(NOT_MOUNTED)?;
        read(&mut opened).map_err(advised)
    }

    /// Returns what `read` makes of a package.
    pub fn loaded<T>(&mut self, path: &str, read: impl FnOnce(&mut Read<'_>) -> Result<T>) -> Result<T> {
        load(&self.game.files, path, &mut self.worker, read)
    }

    /// Does as [`Hand::loaded`] does with a package as the whole game sees it.
    pub fn of_game<T>(&mut self, path: &str, read: impl FnOnce(&mut Read<'_>) -> Result<T>) -> Result<T> {
        load(&self.game.whole, path, &mut self.worker, read)
    }
}

fn load<T>(files: &Files, path: &str, worker: &mut Worker, read: impl FnOnce(&mut Read<'_>) -> Result<T>) -> Result<T> {
    let made = || read(&mut files.package(path, worker)?.context(NOT_MOUNTED)?.load()?);
    made().map_err(advised)
}

/// Returns an error as a person is told it. Where a setting of the game may help, that comes first.
fn advised(error: Error) -> Error {
    match error.chain().find_map(|cause| cause.downcast_ref()) {
        // Nothing else is wrong, so there is nothing to add.
        Some(Refused::NoLayouts) => anyhow!(MAPPINGS),
        Some(Refused::NoLayoutOf(_)) => anyhow!("{MAPPINGS}: {error:#}"),
        Some(Refused::Unsure) => anyhow!("{PRESET}: {error:#}"),
        _ => error,
    }
}
