// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The kind of each file, found when it is first asked for.

use super::Library;
use crate::catalogue::{Query, Row};
use crate::hands::each_with;
use crate::kind::Kind;
use crate::lock::lock;
use std::collections::{BTreeMap, HashMap};
use std::iter;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;

/// The most files opened to sort those of a folder by kind.
pub const SORTED: usize = 5_000;
const UNKNOWN: u8 = u8::MAX;

/// The kinds that were found.
pub struct Kinds {
    /// The [`Kind`] of each row as its place in [`Kind::ALL`], or [`UNKNOWN`].
    seen: Vec<AtomicU8>,
    /// The kinds of assets that the game does not see as an archive holds them, by that archive.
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
    /// Returns how many files below a folder are of each kind, or `None` if that would mean opening too many files.
    pub fn kinds(&self, query: &Query) -> Option<BTreeMap<Kind, usize>> {
        if !self.can_sort(query) {
            return None;
        }
        let mut counts = BTreeMap::new();
        let kinds = self.kinds_of(query.archive, self.catalogue.under(query));
        kinds.into_iter().for_each(|kind| *counts.entry(kind).or_default() += 1);
        Some(counts)
    }

    /// Whether few enough files below a folder have to be opened to tell their kind.
    pub(super) fn can_sort(&self, query: &Query) -> bool {
        let rows = self.catalogue.under(query).iter();
        rows.filter(|&&row| self.known(query.archive, row).is_none()).take(SORTED + 1).count() <= SORTED
    }

    /// Returns the kind of a row of an archive or of the game, if its path tells it or the file was opened before.
    fn known(&self, archive: Option<usize>, row: Row) -> Option<Kind> {
        self.catalogue.kind(row).or_else(|| self.kinds.get(self.apart(archive, row), row))
    }

    /// Returns the kind of each row of an archive or of the game. Files not opened before are opened on every core.
    pub(super) fn kinds_of(&self, archive: Option<usize>, rows: &[Row]) -> Vec<Kind> {
        let unknown: Vec<_> = rows.iter().copied().filter(|&row| self.known(archive, row).is_none()).collect();
        each_with(
            &unknown,
            || self.game.reader(),
            |reader, &row| {
                // An archive can hold another version of the file, of another kind.
                let (apart, path) = (self.apart(archive, row), self.catalogue.path(row));
                let kind = match apart {
                    None => reader.kind(&path),
                    Some(_) => self.source_of(apart).and_then(|source| source.reader().kind(&path)),
                };
                self.kinds.set(apart, row, kind.unwrap_or(Kind::Package));
            },
        );
        rows.iter().map(|&row| self.known(archive, row).unwrap_or(Kind::Other)).collect()
    }
}
