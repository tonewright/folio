// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Opens a game's archives and reports how each one went.

use super::{Library, UNKNOWN};
use crate::catalogue::{Catalogue, Listing};
use crate::profiles::Profile;
use crate::{input, keys, process};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicU8;
use urtext_unreal::{archives, Archive, Game, Mappings, Mounted, OnDisk, Refused};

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
        let (archives, failed) = archives_in(folder)?;
        rows.extend(failed.into_iter().map(|(name, error)| Row::new(folder, &name, Err(error))));
        for archive in archives {
            let listing = Listing::default();
            let opened = archive.open(&keys, profile.engine.paks(), &listing).map(|()| places.len());
            rows.push(Row::new(folder, archive.name(), opened.clone()));
            if opened.is_ok() {
                places.push((folder.clone(), archive.name().to_owned()));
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
    let kinds = std::iter::repeat_with(|| AtomicU8::new(UNKNOWN)).take(catalogue.rows_held()).collect();
    let (older, documents, replaced) = Default::default();
    Ok((Library { game, catalogue, kinds, older, places, profile, documents, replaced }, report))
}

type Failed = Vec<(String, Refused)>;

/// Returns the archives of a folder in the order the engine mounts them, and the files that cannot be read.
pub fn archives_in(folder: &str) -> Result<(Vec<Archive<OnDisk>>, Failed)> {
    let (mut files, mut failed) = (Vec::new(), Vec::new());
    for entry in Path::new(folder).read_dir().with_context(|| folder.to_owned()).context("Cannot open folder")? {
        let entry = entry?;
        if !entry.file_type()?.is_file() || !is_archive(&entry.path()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        match OnDisk::open(&entry.path()) {
            Ok(file) => files.push((name, file)),
            Err(error) => failed.push((name, error.into())),
        }
    }
    Ok((archives(files), failed))
}

/// Returns the game of `mounted` files, read as `profile` says.
pub fn game(mounted: Mounted<OnDisk>, profile: &Profile) -> Result<Game<OnDisk>> {
    let game = Game::new(mounted, profile.engine.packages());
    Ok(if profile.mappings.is_empty() { game } else { game.with_mappings(mappings(&profile.mappings)?) })
}

fn is_archive(path: &Path) -> bool {
    let ext = path.extension().unwrap_or_default();
    ["pak", "utoc", "ucas"].iter().any(|archive| ext.eq_ignore_ascii_case(archive))
}

fn mappings(path: &str) -> Result<Mappings> {
    ensure!(path.to_ascii_lowercase().ends_with(".usmap"), "Select a .usmap file.");
    let bytes = input::read(path, MAPPINGS_BYTES, "Cannot read mappings", "Mappings file exceeds 256 MiB.")?;
    Mappings::read(&bytes).context("Cannot read mappings")
}
