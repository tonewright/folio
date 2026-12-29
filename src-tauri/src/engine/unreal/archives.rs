// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Finds the archives of a game's folders.

use crate::fault::Fault;
use anyhow::{Context, Result};
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use urtext_unreal::{archives, is_archive, Archive, OnDisk, Refused};

/// What a folder and those below it hold.
#[derive(Default)]
pub struct Found {
    /// Each archive with its folder, in the order they mount: a later one replaces the files of an earlier one.
    pub archives: Vec<(String, Archive<OnDisk>)>,
    /// The files that cannot be read, by folder and name.
    pub failed: Vec<(String, String, Refused)>,
}

/// Finds the archives in `folder` and in every folder below it but those to pass over. As in the engine, patches mount after all others.
pub fn archives_in(folder: &str, passes_over: fn(&Path) -> bool) -> Result<Found> {
    let mut found = Found::default();
    let list = |folder: &Path| folder.read_dir().with_context(|| folder.display().to_string());
    list(Path::new(folder)).context(Fault::FolderUnread)?;
    let mut waiting = vec![PathBuf::from(folder)];
    while let Some(folder) = waiting.pop() {
        let place = folder.to_string_lossy().into_owned();
        let (mut files, mut below) = (Vec::new(), Vec::new());
        for entry in list(&folder).context(Fault::FolderUnread)? {
            let entry = entry?;
            let (path, kind) = (entry.path(), entry.file_type()?);
            let name = entry.file_name().to_string_lossy().into_owned();
            if kind.is_dir() && !passes_over(&path) {
                below.push(path);
            } else if kind.is_file() && is_archive(&name) {
                match OnDisk::open(&path) {
                    Ok(file) => files.push((name, file)),
                    Err(error) => found.failed.push((place.clone(), name, error.into())),
                }
            }
        }
        below.sort_by_cached_key(|path| Reverse(by_number(&path.to_string_lossy())));
        waiting.extend(below);
        found.archives.extend(archives(files).into_iter().map(|archive| (place.clone(), archive)));
    }
    found.archives.sort_by_key(|(_, archive)| archive.patch());
    Ok(found)
}

/// Sorts text with its numbers by their value, so that version 4.0.10 comes after 4.0.9.
fn by_number(text: &str) -> Vec<(u64, String)> {
    text.to_lowercase()
        .split_inclusive(|c: char| !c.is_ascii_digit())
        .map(|part| {
            let digits = part.trim_end_matches(|c: char| !c.is_ascii_digit());
            (digits.parse().unwrap_or(0), part[digits.len()..].to_owned())
        })
        .collect()
}
