// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Opens a game's archives and reports how each one went.

use crate::profiles::Profile;
use crate::search::{is_package, Paths};
use crate::{input, keys, process};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::fs;
use std::path::Path;
use urtext_unreal::{archives, All, Game, Mappings, Mounted, OnDisk, Refused};

/// The largest mappings file Folio reads.
const MAPPINGS_BYTES: u64 = 256 << 20;

/// An open game.
pub struct Library {
    pub game: Game<OnDisk>,
    pub paths: Paths,
    /// The process that must not be running while files are read, as [`Profile::process`].
    pub process: String,
}

/// What opening a game found.
#[derive(Default, Serialize)]
pub struct Report {
    pub locked: usize,
    pub archives: Vec<ArchiveRow>,
    pub files: usize,
    pub packages: usize,
}

/// One archive of a [`Report`].
#[derive(Debug, Serialize)]
pub struct ArchiveRow {
    pub name: String,
    folder: String,
    bytes: Option<u64>,
    pub status: Status,
    error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Mounted,
    /// No key opens it.
    Locked,
    Failed,
}

impl ArchiveRow {
    fn new(folder: &str, name: &str, opened: Result<(), Refused>) -> Self {
        let (status, error) = match opened {
            Ok(()) => (Status::Mounted, None),
            Err(Refused::NoKey(_)) => (Status::Locked, None),
            Err(error) => (Status::Failed, Some(error.to_string())),
        };
        let bytes = fs::metadata(Path::new(folder).join(name)).ok().map(|file| file.len());
        Self { name: name.into(), folder: folder.into(), bytes, status, error }
    }
}

/// Opens the archives in a profile's folders. An archive that cannot be opened is reported and left out.
pub fn open(profile: Profile) -> Result<(Library, Report)> {
    process::ensure_closed(&profile.process)?;
    ensure!(!profile.folders.is_empty(), "Choose a Paks folder.");
    let keys = keys::read(&profile.keyfile)?;

    let mut rows = Vec::new();
    let mut mounted = Mounted::default();
    for folder in &profile.folders {
        let mut files = Vec::new();
        for entry in Path::new(folder).read_dir().with_context(|| folder.clone()).context("Cannot open folder")? {
            let entry = entry?;
            if !entry.file_type()?.is_file() || !is_archive(&entry.path()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            match OnDisk::open(&entry.path()) {
                Ok(file) => files.push((name, file)),
                Err(error) => rows.push(ArchiveRow {
                    status: Status::Failed,
                    error: Some(error.to_string()),
                    ..ArchiveRow::new(folder, &name, Ok(()))
                }),
            }
        }
        for archive in archives(files) {
            let opened = archive.open(&keys, profile.engine.paks(), &All);
            let row = ArchiveRow::new(folder, archive.name(), opened);
            if row.status == Status::Mounted {
                mounted.mount(archive);
            }
            rows.push(row);
        }
    }
    ensure!(!rows.is_empty(), "No .pak or .utoc files found.");

    let mut game = Game::new(mounted, profile.engine.packages());
    if !profile.mappings.is_empty() {
        game = game.with_mappings(mappings(&profile.mappings)?);
    }
    let paths = Paths::new(game.files().paths().map(str::to_owned).collect());
    let report = Report {
        locked: rows.iter().filter(|row| row.status == Status::Locked).count(),
        files: paths.all().len(),
        packages: paths.all().iter().filter(|path| is_package(path)).count(),
        archives: rows,
    };
    Ok((Library { game, paths, process: profile.process }, report))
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
