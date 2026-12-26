// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Opens a game's archives and reports how each one went.

use super::folders::archives_in;
use super::{Library, UNKNOWN};
use crate::catalogue::{Catalogue, Listing};
use crate::hands::each;
use crate::profiles::Profile;
use crate::{input, keys, process};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::AtomicU8;
use std::{fs, iter};
use urtext_unreal::{Game, Mappings, Mounted, OnDisk, Refused};

/// The largest mappings file Folio reads.
const MAPPINGS_BYTES: u64 = 256 << 20;

/// What opening a game found.
#[derive(Default, Serialize)]
pub struct Report {
    pub locked: usize,
    pub archives: Vec<Row>,
    pub files: usize,
    pub packages: usize,
}

/// One archive of a [`Report`].
#[derive(Debug, Serialize)]
pub struct Row {
    pub name: String,
    folder: String,
    bytes: Option<u64>,
    pub status: Status,
    error: Option<String>,
    /// The number by which a mounted archive is asked for. A later archive has a higher one.
    pub archive: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Mounted,
    /// No key opens it.
    Locked,
    Failed,
}

impl Row {
    fn new(folder: &str, name: &str, opened: Result<usize, Refused>) -> Self {
        let bytes = fs::metadata(Path::new(folder).join(name)).ok().map(|file| file.len());
        let (status, error) = match &opened {
            Ok(_) => (Status::Mounted, None),
            Err(Refused::NoKey(_)) => (Status::Locked, None),
            Err(error) => (Status::Failed, Some(error.to_string())),
        };
        Self { name: name.into(), folder: folder.into(), bytes, status, error, archive: opened.ok() }
    }
}

/// Opens the archives in a profile's folders. An archive that cannot be opened is reported and left out.
pub fn open(profile: Profile) -> Result<(Library, Report)> {
    process::ensure_closed(&profile.process)?;
    ensure!(!profile.folders.is_empty(), "Choose a Paks folder.");
    let keys = keys::read(&profile.keyfile)?;

    let (mut rows, mut listings, mut places) = (Vec::new(), Vec::new(), Vec::new());
    let mut mounted = Mounted::default();
    for folder in &profile.folders {
        let found = archives_in(folder, profile.engine)?;
        rows.extend(found.failed.into_iter().map(|(folder, name, error)| Row::new(&folder, &name, Err(error))));
        let opened = each(&found.archives, |(_, archive)| {
            let listing = Listing::default();
            archive.open(&keys, profile.engine.paks(), &listing).map(|()| listing)
        });
        for ((folder, archive), opened) in found.archives.into_iter().zip(opened) {
            let (listing, opened) =
                opened.map_or_else(|error| (None, Err(error)), |held| (Some(held), Ok(places.len())));
            rows.push(Row::new(&folder, archive.name(), opened));
            if let Some(listing) = listing {
                places.push((folder, archive.name().to_owned()));
                listings.push(listing);
                mounted.mount(archive);
            }
        }
    }
    ensure!(!rows.is_empty(), "No .pak or .utoc files found.");

    let game = game(mounted, &profile)?;
    let catalogue = Catalogue::new(listings, |path| game.files().holds(path));
    let report = Report {
        locked: rows.iter().filter(|row| row.status == Status::Locked).count(),
        files: catalogue.len(),
        packages: catalogue.packages(),
        archives: rows,
    };
    let kinds = iter::repeat_with(|| AtomicU8::new(UNKNOWN)).take(catalogue.rows_held()).collect();
    let (older, documents, replaced) = Default::default();
    Ok((Library { game, catalogue, kinds, older, places, profile, documents, replaced }, report))
}

/// Returns the game of `mounted` files, read as `profile` says.
pub fn game(mounted: Mounted<OnDisk>, profile: &Profile) -> Result<Game<OnDisk>> {
    let game = Game::new(mounted, profile.engine.packages());
    Ok(if profile.mappings.is_empty() { game } else { game.with_mappings(mappings(&profile.mappings)?) })
}

fn mappings(path: &str) -> Result<Mappings> {
    ensure!(path.to_ascii_lowercase().ends_with(".usmap"), "Select a .usmap file.");
    let bytes = input::read(path, MAPPINGS_BYTES, "Cannot read mappings", "Mappings file exceeds 256 MiB.")?;
    Mappings::read(&bytes).context("Cannot read mappings")
}
