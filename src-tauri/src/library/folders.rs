// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Finds the archives of a game's folders.

use crate::engine::Engine;
use anyhow::{Context, Result};
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use urtext_unreal::{archives, Archive, OnDisk, Refused};

/// What a folder and those below it hold.
#[derive(Default)]
pub struct Found {
    /// Each archive with its folder, in the order they mount: a later one replaces the files of an earlier one.
    pub archives: Vec<(String, Archive<OnDisk>)>,
    /// The files that cannot be read, by folder and name.
    pub failed: Vec<(String, String, Refused)>,
}

/// Finds the archives in `folder` and in every folder below it. As in the engine, patches mount after all others.
pub fn archives_in(folder: &str, engine: Engine) -> Result<Found> {
    let mut found = Found::default();
    let list = |folder: &Path| folder.read_dir().with_context(|| folder.display().to_string());
    list(Path::new(folder)).context("Cannot open folder")?;
    let mut waiting = vec![PathBuf::from(folder)];
    while let Some(folder) = waiting.pop() {
        let place = folder.to_string_lossy().into_owned();
        let (mut files, mut below) = (Vec::new(), Vec::new());
        for entry in list(&folder).context("Cannot open folder")? {
            let entry = entry?;
            let (path, kind) = (entry.path(), entry.file_type()?);
            if kind.is_dir() && !engine.passes_over(&path) {
                below.push(path);
            } else if kind.is_file() && is_archive(&path) {
                let name = entry.file_name().to_string_lossy().into_owned();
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
    found.archives.sort_by_key(|(_, archive)| patch(archive.name()));
    Ok(found)
}

fn is_archive(path: &Path) -> bool {
    let ext = path.extension().unwrap_or_default();
    ["pak", "utoc", "ucas"].iter().any(|archive| ext.eq_ignore_ascii_case(archive))
}

/// The number of a patch (`…_2_P.pak`), 0 if it states none, or `None` for an archive that is no patch.
fn patch(name: &str) -> Option<u32> {
    let name = name.to_ascii_lowercase();
    let rest = name.rsplit_once('.')?.0.strip_suffix("_p")?;
    Some(rest.rsplit_once('_').and_then(|(_, number)| number.parse().ok()).unwrap_or(0))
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
