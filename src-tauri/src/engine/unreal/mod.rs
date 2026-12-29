// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Games made with Unreal Engine, which Urtext reads.

mod archives;
mod document;
pub mod games;
mod hand;
mod json;
mod keys;
mod material;
mod model;
mod motion;
mod naming;
mod properties;
mod reader;

#[cfg(test)]
pub use naming::Packages;

use super::told::{told, Told};
use super::{Archive, Closed, Engine, Game, Given, Opened, Reader};
use crate::catalogue::{Listing, Naming};
use crate::fault::Fault;
use crate::hands::each;
use crate::input;
use anyhow::{ensure, Context, Result};
use archives::archives_in;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use urtext_unreal::files::{Keep, KeptNames};
use urtext_unreal::{All, Departures, Mappings, Mounted, OnDisk, PakDepartures, Refused};

/// The largest mappings file Folio reads.
const MAPPINGS_BYTES: u64 = 256 << 20;
/// What is wrong where Folio does not know how an object is laid out.
const LAYOUTS: Fault = Fault::NeedsMappings;

/// How a game's files differ from the stock engine's.
pub struct Unreal {
    paks: PakDepartures,
    packages: fn() -> Departures,
    /// Whether the game reads another folder in the place of this one.
    passes_over: fn(&Path) -> bool,
}

impl Unreal {
    pub const STOCK: Self = Self { paks: PakDepartures::STOCK, packages: || Departures::STOCK, passes_over: |_| false };
}

type Files = urtext_unreal::Game<OnDisk>;

/// An open game, or one of its archives alone.
struct Opening {
    files: Arc<Files>,
    /// The files of the whole game, in which names are looked up.
    whole: Arc<Files>,
    shared: Arc<Shared>,
}

/// What it takes to open an archive again.
struct Shared {
    engine: &'static Unreal,
    folders: Vec<String>,
    keyfile: String,
    mappings: String,
    /// The folder and the name of each mounted archive, in the order they were mounted.
    places: Vec<(String, String)>,
}

impl Engine for Unreal {
    fn open(&'static self, given: &Given) -> Result<Opened> {
        let keys = keys::read(given.keyfile)?;
        let (mut archives, mut places, mut mounted) = (Vec::new(), Vec::new(), Mounted::default());
        for folder in given.folders {
            let found = archives_in(folder, self.passes_over)?;
            archives.extend(found.failed.into_iter().map(|(folder, name, error)| listed(folder, &name, Err(error))));
            let opened = each(&found.archives, |(_, archive)| {
                let listing = Listing::default();
                archive.open(&keys, self.paks, &Noted(&listing)).map(|()| listing)
            });
            for ((folder, archive), opened) in found.archives.into_iter().zip(opened) {
                if opened.is_ok() {
                    places.push((folder.clone(), archive.name().to_owned()));
                }
                let mounts = opened.is_ok();
                archives.push(listed(folder, archive.name(), opened));
                if mounts {
                    mounted.mount(archive);
                }
            }
        }
        ensure!(!archives.is_empty(), Fault::NoUnrealFiles);
        let files = Arc::new(self.game(mounted, given.mappings)?);
        let shared = Shared {
            engine: self,
            folders: given.folders.to_vec(),
            keyfile: given.keyfile.into(),
            mappings: given.mappings.into(),
            places,
        };
        let game = Opening { whole: files.clone(), files, shared: Arc::new(shared) };
        Ok(Opened { game: Box::new(game), archives })
    }
}

impl Unreal {
    /// Returns the game of `mounted` files, read as the preset says.
    fn game(&self, mounted: Mounted<OnDisk>, mappings: &str) -> Result<Files> {
        let game = Files::new(mounted, (self.packages)());
        Ok(if mappings.is_empty() { game } else { game.with_mappings(read_mappings(mappings)?) })
    }
}

fn read_mappings(path: &str) -> Result<Mappings> {
    ensure!(path.to_ascii_lowercase().ends_with(".usmap"), Fault::MappingsKind);
    let bytes = input::read(path, MAPPINGS_BYTES, Fault::MappingsUnread, Fault::MappingsLarge)?;
    Mappings::read(&bytes).context(Fault::MappingsUnread)
}

fn listed(folder: String, name: &str, opened: Result<Listing, Refused>) -> Archive {
    let bytes = fs::metadata(Path::new(&folder).join(name)).ok().map(|file| file.len());
    let held = opened.map_err(|error| match error {
        Refused::NoKey(_) => Closed::Locked,
        error => Closed::Failed(told(error.into(), LAYOUTS)),
    });
    Archive { folder, name: name.into(), bytes, held }
}

/// Lists every file of an archive that is opened with it.
struct Noted<'l>(&'l Listing);

impl Keep for Noted<'_> {
    fn folder<'k>(&'k self, folder: &'k str) -> Option<KeptNames<'k>> {
        let add = self.0.folder(folder);
        Some(Box::new(move |name| {
            add(name);
            true
        }))
    }
}

impl Game for Opening {
    fn naming(&self) -> &'static dyn Naming {
        &naming::Packages
    }

    fn holds(&self, path: &str) -> bool {
        self.files.files().holds(path)
    }

    fn named(&self, name: &str) -> Option<String> {
        self.whole.files().package_named(name).map(str::to_owned)
    }

    /// The containers beside the archive are mounted without their files, as they name the engine's objects and hold what a
    /// package imports.
    fn alone(&self, wanted: usize) -> Result<Arc<dyn Game>> {
        let shared = &self.shared;
        let keys = keys::read(&shared.keyfile)?;
        let mut mounted = Mounted::default();
        for folder in &shared.folders {
            for (folder, archive) in archives_in(folder, shared.engine.passes_over)?.archives {
                let wanted = shared.places[wanted] == (folder, archive.name().to_owned());
                if wanted || !archive.name().to_ascii_lowercase().ends_with(".pak") {
                    let keep: &dyn Keep = if wanted { &All } else { &|_: &str| false };
                    match archive.open(&keys, shared.engine.paks, keep) {
                        Ok(()) => mounted.mount(archive),
                        Err(error) if wanted => return Err(told(error.into(), LAYOUTS)),
                        Err(_) => {}
                    }
                }
            }
        }
        let files = Arc::new(shared.engine.game(mounted, &shared.mappings)?);
        Ok(Arc::new(Self { files, whole: self.whole.clone(), shared: shared.clone() }))
    }

    fn reader(&self) -> Box<dyn Reader + '_> {
        Box::new(Told { reader: hand::Hand::new(self), layouts: LAYOUTS })
    }
}
