// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An open game: its files, and the files of each of its archives.

use crate::catalogue::{Catalogue, Page, Query, Row, Subfolder};
use crate::kept::Kept;
use crate::profiles::Profile;
use crate::{keys, process};
use anyhow::{ensure, Context, Result};
use folders::archives_in;
use kinds::Kinds;
use serde::{Deserialize, Serialize};
use std::ops::Deref;
use std::path::Path;
use std::sync::Arc;
use urtext_unreal::files::Keep;
use urtext_unreal::{All, Game, Mounted, OnDisk, Reference};

mod folders;
mod kinds;
mod open;
mod read;

#[cfg(test)]
pub use open::Status;
pub use open::{open, Report};
pub use read::opened;

/// What a person is told of a file that no archive holds.
pub const NOT_MOUNTED: &str = "This file is not in the open archives.";

/// One file of the open game.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct File {
    pub path: String,
    /// The archive to read it from, or `None` for the file the game sees.
    pub archive: Option<usize>,
}

impl File {
    /// The file that the game sees at `path`.
    pub fn seen(path: &str) -> Self {
        Self { path: path.into(), archive: None }
    }
}

/// A package that a file refers to.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Link {
    /// The name that the engine has for the package.
    pub name: String,
    /// Where the package is mounted, if it is.
    pub path: Option<String>,
}

/// An open game.
pub struct Library {
    game: Game<OnDisk>,
    catalogue: Catalogue,
    kinds: Kinds,
    /// The folder and the name of each mounted archive, in the order they were mounted.
    places: Vec<(String, String)>,
    profile: Profile,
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

    pub fn link(&self, name: &str) -> Link {
        Link { name: name.into(), path: self.game.files().package_named(name).map(str::to_owned) }
    }

    /// Returns the package that `reference` names, or `None` if it names an object of the package itself.
    pub fn linked(&self, reference: &Reference) -> Option<Link> {
        match reference {
            Reference::Imported { package, .. } => Some(self.link(package)),
            _ => None,
        }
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
        ensure!(query.kind.is_none() || self.can_sort(query), "Too many files to filter by kind.");
        Ok(self.every(query))
    }

    /// Returns the rows that match `query`, however many packages that opens.
    pub fn every(&self, query: &Query) -> Arc<Vec<Row>> {
        self.catalogue.find(query, |rows| self.kinds_of(query.archive, rows))
    }

    /// Returns the row of `file`, or fails if nothing holds it.
    pub fn row(&self, file: &File) -> Result<Row> {
        self.holders(file)?;
        self.catalogue.row(&file.path).context(NOT_MOUNTED)
    }

    /// Whether any archive holds a file at `path`.
    pub fn holds(&self, path: &str) -> bool {
        self.catalogue.row(path).is_some()
    }

    /// Whether files extracted to the folder `to` could lie among the game's own.
    pub fn is_near(&self, to: &Path) -> bool {
        let whole = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_owned());
        let to = whole(to);
        self.profile.folders.iter().map(|folder| whole(Path::new(folder))).any(|folder| {
            // Extracted files keep the folders they have in the archives, such as `Client/Content`.
            let next = folder.strip_prefix(&to).ok().and_then(|below| below.iter().next());
            let same = |held: &Subfolder| {
                next.is_some_and(|next| held.path.trim_end_matches('/').eq_ignore_ascii_case(&next.to_string_lossy()))
            };
            to.starts_with(&folder) || self.subfolders(None, "").iter().any(same)
        })
    }

    pub fn path(&self, row: Row) -> String {
        self.catalogue.path(row)
    }

    /// Returns `archive` if it holds a file in another version than the game sees, which is then read from there.
    pub fn apart(&self, archive: Option<usize>, row: Row) -> Option<usize> {
        archive.filter(|&archive| !self.catalogue.sees(row) || self.catalogue.replaced(archive, row))
    }

    /// Returns the archives that hold `file`, in the order they were mounted, and the one it is read from.
    pub fn holders(&self, file: &File) -> Result<(Vec<usize>, usize)> {
        let row = self.catalogue.row(&file.path).context(NOT_MOUNTED)?;
        let holders = self.catalogue.holders(row);
        let from = match file.archive {
            Some(archive) => holders.contains(&archive).then_some(archive),
            None => holders.last().copied().filter(|_| self.catalogue.sees(row)),
        };
        Ok((holders, from.context(NOT_MOUNTED)?))
    }

    /// Returns the files that `file` is read among. A file that the game sees in another version, or not at all, is read
    /// from its archive alone.
    pub fn source(&self, file: &File) -> Result<Source<'_>> {
        let row = self.catalogue.row(&file.path).context(NOT_MOUNTED)?;
        self.holders(file)?;
        self.source_of(self.apart(file.archive, row))
    }

    /// Returns the files of one archive alone, or of the game.
    pub fn source_of(&self, archive: Option<usize>) -> Result<Source<'_>> {
        match archive {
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
