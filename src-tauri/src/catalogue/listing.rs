// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Notes the paths of an archive while its index is read.

use super::Naming;
use crate::lock::lock;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The files of one archive, by folder.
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
        lock(&self.0)
    }

    /// Returns what adds files to `folder`, which is empty or ends in a slash, by their names.
    pub fn folder(&self, folder: &str) -> impl Fn(&str) + Send + Sync + '_ {
        let place = {
            let mut folders = self.folders();
            let next = folders.held.len();
            let place = *folders.places.entry(folder.to_ascii_lowercase()).or_insert(next);
            if place == next {
                folders.held.push((folder.into(), Vec::new()));
            }
            place
        };
        move |name| self.folders().held[place].1.push(name.into())
    }

    /// Returns each folder with its files. A file that is part of an asset beside it is left out.
    pub fn into_folders(self, naming: &dyn Naming) -> impl Iterator<Item = (String, Vec<Box<str>>)> + '_ {
        let folders = self.0.into_inner().unwrap_or_else(PoisonError::into_inner);
        folders.held.into_iter().map(|(folder, mut names)| {
            // Few folders have a part of an asset at all, so the assets are only listed for one that does.
            let mut assets: Option<HashSet<String>> = None;
            let parts: Vec<bool> = names
                .iter()
                .map(|name| {
                    let wholes = naming.wholes(name);
                    !wholes.is_empty() && {
                        let assets = assets.get_or_insert_with(|| {
                            names
                                .iter()
                                .filter(|name| naming.is_asset(name))
                                .map(|name| name.to_ascii_lowercase())
                                .collect()
                        });
                        wholes.iter().any(|whole| assets.contains(&whole.to_ascii_lowercase()))
                    }
                })
                .collect();
            let mut parts = parts.into_iter();
            names.retain(|_| !parts.next().unwrap_or_default());
            (folder, names)
        })
    }
}
