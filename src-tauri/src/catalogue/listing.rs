// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Notes the paths of an archive while its index is read.

use super::names;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use urtext_unreal::files::{Keep, KeptNames};

/// The files of one archive, by folder. It keeps every file, so opening an archive with it fills it.
#[derive(Default)]
pub struct Listing(Mutex<Folders>);

#[derive(Default)]
struct Folders {
    /// The place in `held` of each folder, by its path in lower case. An old pak names a folder more than once.
    places: HashMap<String, usize>,
    held: Vec<(String, Vec<Box<str>>)>,
}

impl Listing {
    fn folders(&self) -> MutexGuard<'_, Folders> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns each folder with its files. A file that is part of a package beside it is left out.
    pub fn into_folders(self) -> impl Iterator<Item = (String, Vec<Box<str>>)> {
        let folders = self.0.into_inner().unwrap_or_else(PoisonError::into_inner);
        folders.held.into_iter().map(|(folder, mut names)| {
            let packages: HashSet<_> =
                names.iter().filter_map(|name| names::package_stem(name)).map(str::to_ascii_lowercase).collect();
            names.retain(|name| {
                names::part_stem(name).is_none_or(|stem| !packages.contains(&stem.to_ascii_lowercase()))
            });
            (folder, names)
        })
    }
}

impl Keep for Listing {
    fn folder<'k>(&'k self, folder: &'k str) -> Option<KeptNames<'k>> {
        let place = {
            let mut folders = self.folders();
            let next = folders.held.len();
            let place = *folders.places.entry(folder.to_ascii_lowercase()).or_insert(next);
            if place == next {
                folders.held.push((folder.into(), Vec::new()));
            }
            place
        };
        Some(Box::new(move |name| {
            self.folders().held[place].1.push(name.into());
            true
        }))
    }
}
