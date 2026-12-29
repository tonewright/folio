// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Opens a game's archives and reports how each one went.

use super::kinds::Kinds;
use super::Library;
use crate::catalogue::Catalogue;
use crate::engine::{preset, Archive, Closed, Given};
use crate::fault::{Failure, Fault};
use crate::process;
use crate::profiles::Profile;
use anyhow::{ensure, Result};
use serde::Serialize;
use std::path::Path;

/// What opening a game found.
#[derive(Default, Serialize)]
pub struct Report {
    /// The name that the preset gives its engine.
    pub engine: &'static str,
    pub locked: usize,
    pub archives: Vec<Row>,
    pub files: usize,
    /// How many of the files are assets.
    pub assets: usize,
}

/// One archive of a [`Report`].
#[derive(Debug, Serialize)]
pub struct Row {
    pub name: String,
    folder: String,
    bytes: Option<u64>,
    pub status: Status,
    pub error: Option<Failure>,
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

/// Opens the archives in a profile's folders. An archive that cannot be opened is reported and left out. The engine may keep
/// in the folder `kept` what it takes long to find out.
pub fn open(profile: Profile, kept: Option<&Path>) -> Result<(Library, Report)> {
    process::ensure_closed(&profile.process)?;
    ensure!(!profile.folders.is_empty(), Fault::NoFolders);
    let Profile { folders, keyfile, mappings, .. } = &profile;
    let preset = preset(&profile.engine)?;
    let opened = preset.opens.open(&Given { folders, keyfile, mappings, kept })?;

    let (mut rows, mut listings) = (Vec::with_capacity(opened.archives.len()), Vec::new());
    for Archive { folder, name, bytes, held } in opened.archives {
        let (status, error, archive) = match held {
            Ok(listing) => {
                listings.push(listing);
                (Status::Mounted, None, Some(listings.len() - 1))
            }
            Err(Closed::Locked) => (Status::Locked, None, None),
            Err(Closed::Failed(error)) => (Status::Failed, Some(error.into()), None),
        };
        rows.push(Row { name, folder, bytes, status, error, archive });
    }
    let game = opened.game;
    let catalogue = Catalogue::new(listings, game.naming(), |path| game.holds(path));
    let report = Report {
        engine: preset.engine,
        locked: rows.iter().filter(|row| row.status == Status::Locked).count(),
        files: catalogue.len(),
        assets: catalogue.assets(),
        archives: rows,
    };
    let kinds = Kinds::new(catalogue.rows_held());
    Ok((Library { game, catalogue, kinds, profile, replaced: Default::default() }, report))
}
