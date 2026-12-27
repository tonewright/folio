// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The kind of each file, found when it is first asked for.

use super::{opened, File, Library};
use crate::catalogue::{Query, Row};
use crate::hands::each_with;
use crate::kind::Kind;
use crate::lock::lock;
use crate::names::is_package;
use std::collections::{BTreeMap, HashMap};
use std::iter;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use urtext_unreal::Worker;

/// The most packages opened to sort the files of a folder by kind.
const SORTED: usize = 5_000;
const UNKNOWN: u8 = u8::MAX;

/// The kinds that were found.
pub struct Kinds {
    /// The [`Kind`] of each row as its place in [`Kind::ALL`], or [`UNKNOWN`].
    seen: Vec<AtomicU8>,
    /// The kinds of packages that the game does not see as an archive holds them, by that archive.
    older: Mutex<HashMap<(usize, Row), Kind>>,
}

impl Kinds {
    /// Makes the kinds of `rows` files, none of which is known yet.
    pub fn new(rows: usize) -> Self {
        let seen = iter::repeat_with(|| AtomicU8::new(UNKNOWN)).take(rows).collect();
        Self { seen, older: Mutex::default() }
    }

    /// Returns the kind of a row if it was found before, `apart` being an archive to read it from.
    fn get(&self, apart: Option<usize>, row: Row) -> Option<Kind> {
        match apart {
            Some(archive) => lock(&self.older).get(&(archive, row)).copied(),
            None => Kind::ALL.get(usize::from(self.seen[row as usize].load(Relaxed))).copied(),
        }
    }

    fn set(&self, apart: Option<usize>, row: Row, kind: Kind) {
        match apart {
            Some(archive) => _ = lock(&self.older).insert((archive, row), kind),
            None => self.seen[row as usize].store(kind as u8, Relaxed),
        }
    }
}

impl Library {
    /// Returns how many files below a folder are of each kind, or `None` if that would mean opening too many packages.
    pub fn kinds(&self, query: &Query) -> Option<BTreeMap<Kind, usize>> {
        if !self.can_sort(query) {
            return None;
        }
        let mut counts = BTreeMap::new();
        let kinds = self.kinds_of(query.archive, self.catalogue.under(query));
        kinds.into_iter().for_each(|kind| *counts.entry(kind).or_default() += 1);
        Some(counts)
    }

    /// Whether few enough files below a folder are packages that were not opened yet.
    pub(super) fn can_sort(&self, query: &Query) -> bool {
        let packages = self.catalogue.under(query).iter().copied().filter(|&row| self.catalogue.is_package(row));
        let unknown = packages.filter(|&row| self.kinds.get(self.sorted_in(query.archive, row), row).is_none());
        unknown.take(SORTED + 1).count() <= SORTED
    }

    /// Returns the archive to find a row's kind in, or `None` for the game. Only a package's kind depends on its content.
    fn sorted_in(&self, archive: Option<usize>, row: Row) -> Option<usize> {
        self.apart(archive.filter(|_| self.catalogue.is_package(row)), row)
    }

    /// Returns the kind of each row of an archive or of the game. Packages not asked for before are opened on every core.
    pub(super) fn kinds_of(&self, archive: Option<usize>, rows: &[Row]) -> Vec<Kind> {
        let kind = |row: Row| self.kinds.get(self.sorted_in(archive, row), row);
        let unknown: Vec<_> = rows.iter().copied().filter(|&row| kind(row).is_none()).collect();
        each_with(&unknown, |worker, &row| {
            let apart = self.sorted_in(archive, row);
            self.kinds.set(apart, row, self.kind(&File { path: self.catalogue.path(row), archive: apart }, worker));
        });
        rows.iter().map(|&row| kind(row).unwrap_or(Kind::Other)).collect()
    }

    fn kind(&self, file: &File, worker: &mut Worker) -> Kind {
        if !is_package(&file.path) {
            return Kind::of_path(&file.path);
        }
        let Ok(source) = self.source(file) else { return Kind::Package };
        opened(&source, &file.path, worker).map_or(Kind::Package, |opened| Kind::of_package(&opened.header))
    }
}
