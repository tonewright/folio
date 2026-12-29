// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Finds the files of a game on disk.

use crate::fault::Fault;
use crate::names::file_name;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// A file that may be one of the engine's.
#[derive(Clone, Debug)]
pub struct Found {
    pub path: PathBuf,
    /// Its path below the folder that the profile names, with forward slashes.
    pub below: String,
    pub bytes: u64,
    /// When it was last changed, in nanoseconds.
    pub changed: u64,
}

impl Found {
    pub fn name(&self) -> String {
        file_name(&self.below).to_owned()
    }
}

/// The folder that a game downloads updates to, which replace the files it was installed with.
const UPDATES: &str = "Persistent/";

/// Returns every file in `folders` and below. One that replaces others comes after them.
pub fn below(folders: &[String]) -> Result<Vec<Found>> {
    let mut found = Vec::new();
    for folder in folders {
        let from = found.len();
        walk(Path::new(folder), &mut found).context(Fault::FolderUnread)?;
        found[from..].sort_by_cached_key(|file| {
            let path = format!("/{}", file.below).to_ascii_lowercase();
            (path.contains(&format!("/{}", UPDATES.to_ascii_lowercase())), path)
        });
    }
    Ok(found)
}

fn walk(folder: &Path, found: &mut Vec<Found>) -> Result<()> {
    let mut left = vec![(folder.to_owned(), String::new())];
    while let Some((folder, below)) = left.pop() {
        for entry in folder.read_dir().with_context(|| folder.display().to_string())? {
            let entry = entry?;
            let (kind, name) = (entry.file_type()?, entry.file_name().to_string_lossy().into_owned());
            if kind.is_dir() {
                left.push((entry.path(), format!("{below}{name}/")));
            } else if kind.is_file() {
                let about = entry.metadata()?;
                if about.len() == 0 {
                    continue;
                }
                let changed = about.modified().ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok());
                let changed = changed.map_or(0, |at| at.as_nanos() as u64);
                found.push(Found { path: entry.path(), below: format!("{below}{name}"), bytes: about.len(), changed });
            }
        }
    }
    Ok(())
}
