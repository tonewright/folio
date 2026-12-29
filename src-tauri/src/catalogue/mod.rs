// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Every file of a game, by folder and by archive.

mod listing;
mod naming;
mod query;

pub use listing::Listing;
pub use naming::Naming;
pub use query::{Page, Query};

use crate::kind::Kind;
use query::Recent;
use serde::Serialize;
use std::collections::HashMap;
use std::ops::Range;

/// A file's number in the [`Catalogue`].
pub type Row = u32;

/// Every file of a game. A file has one row however many archives hold it, as they differ by its content alone.
///
/// Rows are sorted by folder, then by name, both without regard to case, as the engine compares them. So the files below
/// a folder are one range of rows, with the folder's own files first.
pub struct Catalogue {
    /// The folders that hold files, each with the slash it ends in.
    folders: Vec<Folder>,
    files: Vec<File>,
    /// The rows that the game sees.
    game: Vec<Row>,
    /// The rows of each archive, in the order the archives were mounted.
    archives: Vec<Vec<Row>>,
    recent: Recent,
    naming: &'static dyn Naming,
}

struct Folder {
    path: Box<str>,
    /// The path in lower case, which folders are sorted by.
    key: Box<str>,
    first: Row,
}

struct File {
    folder: u32,
    /// Its kind, or `None` if it has to be opened to tell.
    kind: Option<Kind>,
    name: Box<str>,
}

/// A folder directly inside another.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Subfolder {
    /// The whole path, which ends in a slash.
    pub path: String,
    /// The number of files at any depth.
    pub files: usize,
    /// Whether it has folders of its own.
    pub nested: bool,
}

struct Entry {
    folder: u32,
    archive: u32,
    name: Box<str>,
}

fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes().map(|b| b.to_ascii_lowercase()).cmp(b.bytes().map(|b| b.to_ascii_lowercase()))
}

impl Catalogue {
    /// Makes the catalogue of `listings`, one for each archive in the order they were mounted. `sees` says whether the game
    /// has a file at a path, which a patch can remove.
    pub fn new(listings: Vec<Listing>, naming: &'static dyn Naming, sees: impl Fn(&str) -> bool) -> Self {
        let mut archives = vec![Vec::new(); listings.len()];
        let mut places = HashMap::new();
        let mut paths: Vec<(String, String)> = Vec::new();
        let mut entries = Vec::new();
        for (archive, listing) in listings.into_iter().enumerate() {
            for (path, held) in listing.into_folders(naming).filter(|(_, held)| !held.is_empty()) {
                let key = path.to_ascii_lowercase();
                let folder = *places.entry(key.clone()).or_insert_with(|| {
                    paths.push((key, path));
                    paths.len() as u32 - 1
                });
                entries.extend(held.into_iter().map(|name| Entry { folder, archive: archive as u32, name }));
            }
        }
        let mut order: Vec<_> = (0..paths.len()).collect();
        order.sort_unstable_by(|&a, &b| paths[a].0.cmp(&paths[b].0));
        let mut ranks = vec![0; paths.len()];
        for (rank, &at) in order.iter().enumerate() {
            ranks[at] = rank as u32;
        }
        entries.iter_mut().for_each(|entry| entry.folder = ranks[entry.folder as usize]);
        // The index of an archive is mostly in this order, which a stable sort makes use of.
        entries.sort_by(|a, b| a.folder.cmp(&b.folder).then_with(|| by_name(&a.name, &b.name)));

        let mut folders: Vec<_> = order
            .into_iter()
            .map(|at| {
                let (key, path) = std::mem::take(&mut paths[at]);
                Folder { path: path.into(), key: key.into(), first: 0 }
            })
            .collect();
        let mut files: Vec<File> = Vec::new();
        for Entry { folder, archive, name } in entries {
            match files.last_mut() {
                // The last archive's spelling is the one the game uses.
                Some(last) if last.folder == folder && last.name.eq_ignore_ascii_case(&name) => last.name = name,
                last => {
                    if last.is_none_or(|last| last.folder != folder) {
                        folders[folder as usize].first = files.len() as Row;
                    }
                    files.push(File { folder, kind: naming.kind(&name), name });
                }
            }
            let rows: &mut Vec<Row> = &mut archives[archive as usize];
            let row = files.len() as Row - 1;
            if rows.last() != Some(&row) {
                rows.push(row);
            }
        }
        let mut catalogue = Self { folders, files, game: Vec::new(), archives, recent: Recent::default(), naming };
        // A patch can hold a part of an asset alone. In the game it belongs to the asset, which another archive holds.
        let part = |path: &str| naming.wholes(path).iter().any(|whole| catalogue.row(whole).is_some());
        let seen = |&row: &Row| Some(catalogue.path(row)).is_some_and(|path| !part(&path) && sees(&path));
        catalogue.game = (0..catalogue.files.len() as Row).filter(seen).collect();
        catalogue
    }

    /// Returns the rows of an archive, or those the game sees.
    fn source(&self, archive: Option<usize>) -> &[Row] {
        match archive {
            Some(archive) => self.archives.get(archive).map_or(&[], Vec::as_slice),
            None => &self.game,
        }
    }

    /// The number of files the game sees.
    pub fn len(&self) -> usize {
        self.game.len()
    }

    /// The number of rows, of which the game may not see all.
    pub fn rows_held(&self) -> usize {
        self.files.len()
    }

    /// The number of assets the game sees.
    pub fn assets(&self) -> usize {
        self.game.iter().filter(|&&row| self.naming.is_asset(&self.files[row as usize].name)).count()
    }

    /// The kind of a file, or `None` if it has to be opened to tell.
    pub fn kind(&self, row: Row) -> Option<Kind> {
        self.files[row as usize].kind
    }

    pub fn path(&self, row: Row) -> String {
        let file = &self.files[row as usize];
        format!("{}{}", self.folders[file.folder as usize].path, file.name)
    }

    /// Returns the row of the file at `path`.
    pub fn row(&self, path: &str) -> Option<Row> {
        let (folder, name) = path.split_at(path.rfind('/').map_or(0, |at| at + 1));
        let folder = folder.to_ascii_lowercase();
        let folder = self.folders.binary_search_by(|held| (*held.key).cmp(&folder)).ok()?;
        let rows = self.rows(folder..folder + 1);
        let held = &self.files[rows.start as usize..rows.end as usize];
        held.binary_search_by(|file| by_name(&file.name, name)).ok().map(|at| rows.start + at as Row)
    }

    /// Returns the archives that hold a file, the one the game reads last.
    pub fn holders(&self, row: Row) -> Vec<usize> {
        (0..self.archives.len()).filter(|&archive| self.archives[archive].binary_search(&row).is_ok()).collect()
    }

    /// Whether a later archive than `archive` holds the file of a row, or for an asset any of its parts.
    pub fn replaced(&self, archive: usize, row: Row) -> bool {
        let path = self.path(row);
        let later = self.archives.get(archive + 1..).unwrap_or_default();
        let mut rows = self.naming.stored(&path).into_iter().filter_map(|(_, path)| self.row(&path));
        rows.any(|row| later.iter().any(|held| held.binary_search(&row).is_ok()))
    }

    /// Whether the game sees a file, so that no patch has removed it.
    pub fn sees(&self, row: Row) -> bool {
        self.game.binary_search(&row).is_ok()
    }

    /// Returns the folders whose path begins with `path`, which is empty or ends in a slash.
    fn below(&self, path: &str) -> Range<usize> {
        let key = path.to_ascii_lowercase();
        let start = self.folders.partition_point(|folder| *folder.key < *key);
        let more = self.folders[start..].partition_point(|folder| folder.key.starts_with(&key));
        start..start + more
    }

    fn rows(&self, folders: Range<usize>) -> Range<Row> {
        let first = |folder: usize| self.folders.get(folder).map_or(self.files.len() as Row, |folder| folder.first);
        first(folders.start)..first(folders.end)
    }

    /// Returns the rows of a source that lie below some folders.
    fn within(&self, archive: Option<usize>, folders: Range<usize>) -> &[Row] {
        let rows = self.rows(folders);
        let source = self.source(archive);
        let start = source.partition_point(|&row| row < rows.start);
        &source[start..start + source[start..].partition_point(|&row| row < rows.end)]
    }

    /// Returns the folders directly inside `folder` that hold files of an archive, or of the game.
    pub fn subfolders(&self, archive: Option<usize>, folder: &str) -> Vec<Subfolder> {
        let mut found = Vec::new();
        let Range { start: mut at, end } = self.below(folder);
        while at < end {
            let inside = &self.folders[at].path[folder.len()..];
            let Some(slash) = inside.find('/') else {
                at += 1;
                continue;
            };
            let path = self.folders[at].path[..folder.len() + slash + 1].to_owned();
            let below = self.below(&path);
            at = below.end;
            let files = self.within(archive, below.clone()).len();
            if files > 0 {
                let own = self.folders[below.start].path.len() == path.len();
                let deeper = below.start + usize::from(own)..below.end;
                let nested = !self.within(archive, deeper).is_empty();
                found.push(Subfolder { path, files, nested });
            }
        }
        found
    }
}

#[cfg(test)]
mod tests;
