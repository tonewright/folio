// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An open game: its files, and the files of each of its archives.

use crate::catalogue::{is_package, Catalogue, Page, Query, Row, Subfolder};
use crate::document::Document;
use crate::kept::Kept;
use crate::kind::Kind;
use crate::profiles::Profile;
use crate::{keys, process};
use anyhow::{ensure, Context, Result};
use folders::archives_in;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::ops::Deref;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};
use urtext_unreal::files::Keep;
use urtext_unreal::{All, Game, Mounted, OnDisk, Worker};

mod folders;
mod open;

#[cfg(test)]
pub use open::Status;
pub use open::{open, Report};

/// The most packages opened to sort the files of a folder by kind.
const SORTED: usize = 5_000;
const UNKNOWN: u8 = u8::MAX;

/// One file of the open game.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct File {
    pub path: String,
    /// The archive to read it from, or `None` for the file the game sees.
    pub archive: Option<usize>,
}

/// An open game.
pub struct Library {
    game: Game<OnDisk>,
    catalogue: Catalogue,
    /// The [`Kind`] of each row as its place in [`Kind::ALL`], or [`UNKNOWN`].
    kinds: Vec<AtomicU8>,
    /// The kinds of packages that the game does not see as an archive holds them, by that archive.
    older: Mutex<HashMap<(usize, Row), Kind>>,
    /// The folder and the name of each mounted archive, in the order they were mounted.
    places: Vec<(String, String)>,
    profile: Profile,
    pub(crate) documents: Kept<File, Document>,
    /// The archive that a replaced file was last read from, opened alone.
    replaced: Kept<usize, Game<OnDisk>>,
}

/// The files that one file is read among.
pub enum Source<'a> {
    Game(&'a Game<OnDisk>),
    Alone(Arc<Game<OnDisk>>),
}

impl Deref for Source<'_> {
    type Target = Game<OnDisk>;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Game(game) => game,
            Self::Alone(game) => game,
        }
    }
}

impl Library {
    /// Fails while the game runs, as its files must not be read then.
    pub fn ensure_closed(&self) -> Result<()> {
        process::ensure_closed(&self.profile.process)
    }

    /// The files that the game sees, ignoring those that an archive holds in vain.
    pub fn game(&self) -> &Game<OnDisk> {
        &self.game
    }

    pub fn subfolders(&self, archive: Option<usize>, folder: &str) -> Vec<Subfolder> {
        self.catalogue.subfolders(archive, folder)
    }

    /// Fails for a query by kind if that would mean opening too many packages.
    pub fn search(&self, query: &Query, offset: usize, limit: usize) -> Result<Page> {
        Ok(self.catalogue.page(&self.matching(query)?, offset, limit))
    }

    /// Returns the place of the file at `path` among those that match `query`.
    pub fn place(&self, query: &Query, path: &str) -> Result<Option<usize>> {
        Ok(self.catalogue.place(&self.matching(query)?, path))
    }

    fn matching(&self, query: &Query) -> Result<Arc<Vec<Row>>> {
        ensure!(query.kind.is_none() || self.can_sort(query), "Too many files to sort by kind.");
        Ok(self.catalogue.find(query, |rows| self.kinds_of(query.archive, rows)))
    }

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
    fn can_sort(&self, query: &Query) -> bool {
        let packages = self.catalogue.under(query).iter().copied().filter(|&row| self.catalogue.is_package(row));
        let unknown = packages.filter(|&row| self.known(self.sorted_in(query.archive, row), row).is_none());
        unknown.take(SORTED + 1).count() <= SORTED
    }

    /// Returns `archive` if it holds a file in another version than the game sees, which is then read from there.
    fn apart(&self, archive: Option<usize>, row: Row) -> Option<usize> {
        archive.filter(|&archive| !self.catalogue.sees(row) || self.catalogue.replaced(archive, row))
    }

    /// Returns the archive to find a row's kind in, or `None` for the game. Only a package's kind depends on its content.
    fn sorted_in(&self, archive: Option<usize>, row: Row) -> Option<usize> {
        self.apart(archive.filter(|_| self.catalogue.is_package(row)), row)
    }

    /// Returns the kind of a row if it was found before, `apart` being an archive to read it from.
    fn known(&self, apart: Option<usize>, row: Row) -> Option<Kind> {
        match apart {
            Some(archive) => self.older.lock().unwrap_or_else(PoisonError::into_inner).get(&(archive, row)).copied(),
            None => Kind::ALL.get(usize::from(self.kinds[row as usize].load(Relaxed))).copied(),
        }
    }

    /// Returns the kind of each row of an archive or of the game. Packages not asked for before are opened on every core.
    fn kinds_of(&self, archive: Option<usize>, rows: &[Row]) -> Vec<Kind> {
        let kind = |row: Row| self.known(self.sorted_in(archive, row), row);
        let unknown: Vec<_> = rows.iter().copied().filter(|&row| kind(row).is_none()).collect();
        let next = AtomicUsize::new(0);
        let work = || {
            let mut worker = Worker::default();
            while let Some(&row) = unknown.get(next.fetch_add(1, Relaxed)) {
                let apart = self.sorted_in(archive, row);
                let kind = self.kind(&File { path: self.catalogue.path(row), archive: apart }, &mut worker);
                match apart {
                    Some(archive) => {
                        self.older.lock().unwrap_or_else(PoisonError::into_inner).insert((archive, row), kind);
                    }
                    None => self.kinds[row as usize].store(kind as u8, Relaxed),
                }
            }
        };
        let threads = std::thread::available_parallelism().map_or(1, usize::from).min(unknown.len().div_ceil(16));
        std::thread::scope(|scope| {
            for _ in 1..threads {
                scope.spawn(work);
            }
            work();
        });
        rows.iter().map(|&row| kind(row).unwrap_or(Kind::Other)).collect()
    }

    fn kind(&self, file: &File, worker: &mut Worker) -> Kind {
        if !is_package(&file.path) {
            return Kind::of_path(&file.path);
        }
        let Ok(source) = self.source(file) else { return Kind::Package };
        match source.package(&file.path, worker) {
            Ok(Some(opened)) => Kind::of_package(&opened.header),
            _ => Kind::Package,
        }
    }

    /// Returns the archives that hold `file`, in the order they were mounted, and the one it is read from.
    pub fn holders(&self, file: &File) -> Result<(Vec<usize>, usize)> {
        let row = self.catalogue.row(&file.path).context("This file is not mounted.")?;
        let holders = self.catalogue.holders(row);
        let from = match file.archive {
            Some(archive) => holders.contains(&archive).then_some(archive),
            None => holders.last().copied().filter(|_| self.catalogue.sees(row)),
        };
        Ok((holders, from.context("This file is not mounted.")?))
    }

    /// Returns the files that `file` is read among. A file that the game sees in another version, or not at all, is read
    /// from its archive alone.
    pub fn source(&self, file: &File) -> Result<Source<'_>> {
        let row = self.catalogue.row(&file.path).context("This file is not mounted.")?;
        self.holders(file)?;
        match self.apart(file.archive, row) {
            Some(archive) => self.replaced.get(&archive, || self.alone(archive)).map(Source::Alone),
            None => Ok(Source::Game(&self.game)),
        }
    }

    /// Opens one archive by itself. The containers beside it are mounted without their files, as they name the engine's
    /// objects and hold what a package imports.
    fn alone(&self, wanted: usize) -> Result<Game<OnDisk>> {
        let keys = keys::read(&self.profile.keyfile)?;
        let mut mounted = Mounted::default();
        for folder in &self.profile.folders {
            for (folder, archive) in archives_in(folder, self.profile.engine)?.archives {
                let wanted = self.places[wanted] == (folder, archive.name().to_owned());
                if wanted || !archive.name().to_ascii_lowercase().ends_with(".pak") {
                    let keep: &dyn Keep = if wanted { &All } else { &|_: &str| false };
                    match archive.open(&keys, self.profile.engine.paks(), keep) {
                        Ok(()) => mounted.mount(archive),
                        Err(error) if wanted => return Err(error.into()),
                        Err(_) => {}
                    }
                }
            }
        }
        open::game(mounted, &self.profile)
    }
}
