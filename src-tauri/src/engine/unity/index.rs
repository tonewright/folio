// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The paths of a game's assets, and the asset at each.

use super::classes::{is_shown, name};
use super::files::Found;
use super::Files;
use crate::catalogue::Listing;
use crate::fault::Fault;
use crate::hands::each;
use anyhow::{ensure, Result};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::ops::Range;
use urtext_unity::{Asset, Catalogue, FileId, Indexer, Page, ReadAt, Wanted};

/// An asset by its place in the [`Catalogue`].
pub type At = u32;

pub struct Index {
    /// The assets of each file on disk, and the folder of those without a path of their own.
    pages: Vec<(Range<At>, String)>,
    /// The page of each archive that a person sees.
    archives: Vec<usize>,
    /// The hash of the path of each asset, in order. Of two with one path, the one that replaces the other is later.
    paths: Vec<(u64, At)>,
    /// Each asset by its file and its number there, in order.
    ids: Vec<(FileId, i64, At)>,
}

/// Stands for a file whose bytes are not asked for.
struct Unread(u64);

impl ReadAt for Unread {
    fn read_at(&self, _: u64, _: &mut [u8]) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn len(&self) -> u64 {
        self.0
    }
}

/// Returns how many assets a page lists, which only a game of that page alone says.
fn count(page: &Page) -> usize {
    let game = Indexer::new(Wanted::default()).game(vec![(Unread(page.source_len()), page.clone())]);
    game.map_or(0, |game| game.catalogue().len())
}

/// Returns the same for two texts that differ in case alone.
pub fn hash(path: &str) -> u64 {
    let mut hash = DefaultHasher::new();
    path.bytes().for_each(|byte| byte.to_ascii_lowercase().hash(&mut hash));
    hash.finish()
}

/// Returns `text` as part of a path that Windows can store. A slash stays if it is one `within` a path.
fn plain(text: &str, within: bool) -> String {
    let refused = |c: char| c < ' ' || "\\:*?\"<>|".contains(c) || (c == '/' && !within);
    text.chars().take(LENGTH).map(|c| if refused(c) { '_' } else { c }).collect()
}

/// The most characters of a path that a bundle or a name gives. Every reference to an asset is shown by its path.
const LENGTH: usize = 1_000;

/// Comes before the number of an asset in its exact path. No path has it.
const OWN: char = '\0';

/// Returns the path of an asset, with its number if another of the same file has the same name.
fn path(asset: &Asset, folder: &str, numbered: bool) -> String {
    let (within, file) = asset.path.rsplit_once('/').map_or(("", asset.path), |(within, file)| (within, file));
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let own = plain(if asset.name.is_empty() { stem } else { asset.name }, false);
    let number = if numbered || own.is_empty() { format!("#{}", asset.id) } else { String::new() };
    let space = if own.is_empty() || number.is_empty() { "" } else { " " };
    let class = name(asset.class);
    if asset.path.is_empty() {
        format!("{folder}{own}{space}{number}.{class}")
    } else {
        let slash = if within.is_empty() { "" } else { "/" };
        format!("{}{slash}{own}{space}{number}.{class}", plain(within.trim_matches('/'), true))
    }
}

impl Index {
    /// Finds the paths of the assets of `files`, which were `read` in that order. Returns with them the files on disk that a
    /// person sees as archives, each with its assets.
    pub fn new(files: &Files, read: &[(Found, Page)]) -> Result<(Self, Vec<(usize, Listing)>)> {
        let (catalogue, mut pages, mut next) = (files.catalogue(), Vec::with_capacity(read.len()), 0);
        for ((file, _), count) in read.iter().zip(each(read, |(_, page)| count(page))) {
            pages.push((next..next + count as At, format!("{}/", file.below)));
            next += count as At;
        }
        ensure!(next as usize == catalogue.len(), Fault::GameChanged);

        let made = each(&pages, |(range, folder)| {
            let (listing, mut seen, mut held) = (Listing::default(), HashSet::new(), Vec::new());
            for at in range.clone() {
                let Some(asset) = catalogue.asset(at as usize).filter(|asset| is_shown(asset.class)) else { continue };
                let mut whole = path(&asset, folder, false);
                if !seen.insert(hash(&whole)) {
                    whole = path(&asset, folder, true);
                    seen.insert(hash(&whole));
                }
                let (folder, name) = whole.split_at(whole.rfind('/').map_or(0, |slash| slash + 1));
                listing.folder(folder)(name);
                held.push((hash(&whole), at));
            }
            (listing, held)
        });
        let (mut archives, mut listings, mut paths) = (Vec::new(), Vec::new(), Vec::new());
        for (page, (listing, held)) in made.into_iter().enumerate() {
            if !held.is_empty() {
                archives.push(page);
                listings.push((page, listing));
                paths.extend(held);
            }
        }
        paths.sort_unstable();
        let mut ids: Vec<_> = catalogue.assets().zip(0..).map(|(asset, at)| (asset.file, asset.id, at)).collect();
        ids.sort_unstable();
        Ok((Self { pages, archives, paths, ids }, listings))
    }

    /// Returns the number of the file on disk that holds an asset.
    pub fn page(&self, at: At) -> usize {
        self.pages.partition_point(|(range, _)| range.end <= at)
    }

    /// Returns the asset at `path`, as the game sees it or in one archive, or the one of an [exact](Self::exact) path.
    pub fn find(&self, path: &str, archive: Option<usize>) -> Option<At> {
        let (path, own) = path.split_once(OWN).map_or((path, None), |(path, own)| (path, Some(own)));
        let mut held = self.of(hash(path)).iter().rev().map(|&(_, at)| at);
        if let Some(own) = own {
            let own: At = own.parse().ok()?;
            return held.find(|&at| at == own);
        }
        match archive {
            None => held.next(),
            Some(archive) => {
                let page = *self.archives.get(archive)?;
                held.find(|&at| self.page(at) == page)
            }
        }
    }

    fn of(&self, hash: u64) -> &[(u64, At)] {
        let from = self.paths.partition_point(|&(held, _)| held < hash);
        &self.paths[from..from + self.paths[from..].partition_point(|&(held, _)| held == hash)]
    }

    /// Returns the asset numbered `id` in `file`, if it is listed.
    pub fn numbered(&self, file: FileId, id: i64) -> Option<At> {
        let place = self.ids.binary_search_by(|&(held, number, _)| (held, number).cmp(&(file, id))).ok()?;
        Some(self.ids[place].2)
    }

    /// Returns the path of an asset, if a person sees it.
    pub fn path(&self, catalogue: &Catalogue, at: At) -> Option<String> {
        let asset = catalogue.asset(at as usize).filter(|asset| is_shown(asset.class))?;
        let folder = &self.pages[self.page(at)].1;
        [false, true].map(|numbered| path(&asset, folder, numbered)).into_iter().find(|path| {
            let held = self.of(hash(path));
            held.iter().any(|&(_, held)| held == at)
        })
    }

    /// Whether an asset is the one that the game sees at its path.
    pub fn sees(&self, catalogue: &Catalogue, at: At) -> bool {
        self.path(catalogue, at).is_some_and(|path| self.find(&path, None) == Some(at))
    }

    /// Returns the path of an asset, and what tells it from another of that path if the game sees that one there.
    pub fn exact(&self, catalogue: &Catalogue, at: At) -> Option<String> {
        let path = self.path(catalogue, at)?;
        Some(if self.find(&path, None) == Some(at) { path } else { format!("{path}{OWN}{at}") })
    }

    /// Returns the assets that lie in a file on disk.
    pub fn on(&self, page: usize) -> Range<At> {
        self.pages[page].0.clone()
    }
}
