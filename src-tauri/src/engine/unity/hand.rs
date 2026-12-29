// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What one thread reads the objects of a game with, and follows their references.

use super::classes;
use super::index::At;
use super::{class, Opening};
use crate::assets::Link;
use crate::fault::Fault;
use anyhow::{Context, Result};
use std::collections::HashMap;
use urtext_unity::assets::Data;
use urtext_unity::{FileId, Loaded, Opened, Reference, Worker};

/// The most references of one asset that are followed to other files, each of which may have to be opened.
const FOLLOWED: usize = 5_000;

pub struct Hand<'g> {
    pub game: &'g Opening,
    pub worker: Worker,
    /// Where the references of the last asset led, and how many were followed to other files.
    known: HashMap<(FileId, Reference), Option<At>>,
    followed: usize,
    /// How many assets were read to find by name what the last one shows.
    pub searched: usize,
}

/// An object that is read.
pub struct Object {
    /// Its place among the assets, if it is one.
    pub at: Option<At>,
    pub file: Opened,
    pub id: i64,
    pub class: i32,
    pub loaded: Loaded,
}

impl<'g> Hand<'g> {
    pub fn new(game: &'g Opening) -> Self {
        Self { game, worker: Worker::default(), known: HashMap::new(), followed: 0, searched: 0 }
    }

    /// Reads the object of a file that has the number `id`.
    pub fn load(&mut self, file: &Opened, id: i64) -> Result<Loaded> {
        Ok(self.game.held.files.load(file, id, &mut self.worker)?)
    }

    /// Opens the file that holds the asset at `path`, and returns its place among the assets and its number there.
    pub fn opened(&mut self, path: &str) -> Result<(At, Opened, i64)> {
        let held = &self.game.held;
        let at = held.index.find(path, self.game.only).context(Fault::NotFound)?;
        let asset = held.files.catalogue().asset(at as usize).context(Fault::NotFound)?;
        Ok((at, held.files.open(asset.file, &mut self.worker)?, asset.id))
    }

    /// Reads the asset at `path`.
    pub fn object(&mut self, path: &str) -> Result<Object> {
        self.known.clear();
        self.followed = 0;
        self.searched = 0;
        let (at, file, id) = self.opened(path)?;
        self.read(at, file, id)
    }

    /// Reads an asset by its place among them.
    pub fn at(&mut self, at: At) -> Result<Object> {
        let files = &self.game.held.files;
        let asset = files.catalogue().asset(at as usize).context(Fault::NotFound)?;
        let file = files.open(asset.file, &mut self.worker)?;
        self.read(at, file, asset.id)
    }

    fn read(&mut self, at: At, file: Opened, id: i64) -> Result<Object> {
        let (class, loaded) = (self.class_of(&file, id), self.load(&file, id)?);
        Ok(Object { at: Some(at), file, id, class, loaded })
    }

    /// Returns the number of the class of an object, or 0 if the file has none of that number.
    pub fn class_of(&self, file: &Opened, id: i64) -> i32 {
        file.file().find(id).map_or(0, |object| class(file, object))
    }

    /// Reads the object that a reference in `from` leads to.
    pub fn followed(&mut self, from: &Opened, to: Reference) -> Result<Object> {
        let target = self.game.held.files.follow(from, to, &mut self.worker)?;
        let (class, loaded) = (self.class_of(&target.file, target.id), self.load(&target.file, target.id)?);
        let at = self.game.held.index.numbered(target.file.id(), target.id);
        Ok(Object { at, file: target.file, id: target.id, class, loaded })
    }

    /// Returns the path of the asset that a reference in `from` leads to, if it leads to one.
    pub fn path(&mut self, from: &Opened, to: Reference) -> Option<String> {
        let at = self.leads(from, to)?;
        self.game.held.index.path(self.game.held.files.catalogue(), at)
    }

    /// Returns the same, exact even where the game sees another asset at that path.
    pub fn exact(&mut self, from: &Opened, to: Reference) -> Option<String> {
        let at = self.leads(from, to)?;
        self.game.held.index.exact(self.game.held.files.catalogue(), at)
    }

    /// Returns the place of the asset that a reference leads to.
    pub fn leads(&mut self, from: &Opened, to: Reference) -> Option<At> {
        let held = &self.game.held;
        if let Some(known) = self.known.get(&(from.id(), to)) {
            return *known;
        }
        let place = match to.file {
            0 => Some((from.id(), to.id)),
            _ if self.followed >= FOLLOWED => None,
            _ => {
                self.followed += 1;
                held.files.follow(from, to, &mut self.worker).ok().map(|target| (target.file.id(), target.id))
            }
        };
        let at = place.and_then(|(file, id)| held.index.numbered(file, id));
        self.known.insert((from.id(), to), at);
        at
    }

    pub fn link(&mut self, from: &Opened, to: Reference) -> Option<Link> {
        self.path(from, to).map(|path| Link { name: path.clone(), path: Some(path) })
    }

    /// Returns what a reference that leads to no asset is called.
    pub fn unlisted(&self, from: &Opened, to: Reference) -> String {
        match to.file {
            0 => format!("{} #{}", classes::name(self.class_of(from, to.id)), to.id),
            _ => format!("#{} {}", to.id, from.file().external(to.file).unwrap_or_default()),
        }
    }

    /// Reads the bytes at `data`, which an object of `from` states.
    pub fn fetched<'b>(&mut self, from: &Opened, data: &Data<'b>, out: &'b mut Vec<u8>) -> Result<&'b [u8]> {
        Ok(self.game.held.files.fetch(from, data, &mut self.worker, out)?)
    }
}
