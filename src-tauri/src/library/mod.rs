// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An open game: its files, and the files of each of its archives.

use crate::assets::Link;
use crate::catalogue::{Catalogue, Naming, Page, Query, Row, Subfolder};
use crate::engine::{Bytes, Game, Reader};
use crate::fault::Fault;
use crate::kept::Kept;
use crate::process;
use crate::profiles::Profile;
use anyhow::{ensure, Context, Result};
use kinds::Kinds;
use serde::Deserialize;
use std::ops::Deref;
use std::path::Path;
use std::sync::Arc;

mod kinds;
mod open;
mod partners;

#[cfg(test)]
pub use open::Status;
pub use open::{open, Report};
pub use partners::Partners;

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

/// An open game.
pub struct Library {
    game: Box<dyn Game>,
    catalogue: Catalogue,
    kinds: Kinds,
    profile: Profile,
    /// The archive that a replaced file was last read from, opened alone.
    replaced: Kept<usize, Arc<dyn Game>>,
}

/// The files that one file is read among.
pub enum Source<'a> {
    Game(&'a dyn Game),
    Alone(Arc<Arc<dyn Game>>),
}

impl<'a> Deref for Source<'a> {
    type Target = dyn Game + 'a;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Game(game) => *game,
            Self::Alone(game) => &***game,
        }
    }
}

impl Library {
    /// Fails while the game runs, as its files must not be read then.
    pub fn ensure_closed(&self) -> Result<()> {
        process::ensure_closed(&self.profile.process)
    }

    /// The files that the game sees, ignoring those that an archive holds in vain.
    pub fn game(&self) -> &dyn Game {
        &*self.game
    }

    pub fn naming(&self) -> &'static dyn Naming {
        self.game.naming()
    }

    pub fn link(&self, name: &str) -> Link {
        Link { name: name.into(), path: self.game.named(name) }
    }

    pub fn subfolders(&self, archive: Option<usize>, folder: &str) -> Vec<Subfolder> {
        self.catalogue.subfolders(archive, folder)
    }

    /// Fails for a query by kind if that would mean opening too many files.
    pub fn search(&self, query: &Query, offset: usize, limit: usize) -> Result<Page> {
        Ok(self.catalogue.page(&self.matching(query)?, offset, limit))
    }

    /// Returns the place of the file at `path` among those that match `query`.
    pub fn place(&self, query: &Query, path: &str) -> Result<Option<usize>> {
        Ok(self.catalogue.place(&self.matching(query)?, path))
    }

    fn matching(&self, query: &Query) -> Result<Arc<Vec<Row>>> {
        ensure!(query.kind.is_none() || self.can_sort(query), Fault::ManyFiles);
        Ok(self.every(query))
    }

    /// Returns the rows that match `query`, however many files that opens.
    pub fn every(&self, query: &Query) -> Arc<Vec<Row>> {
        self.catalogue.find(query, |rows| self.kinds_of(query.archive, rows))
    }

    /// Returns the row of `file`, or fails if nothing holds it.
    pub fn row(&self, file: &File) -> Result<Row> {
        self.holders(file)?;
        self.catalogue.row(&file.path).context(Fault::NotFound)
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
        let row = self.catalogue.row(&file.path).context(Fault::NotFound)?;
        let holders = self.catalogue.holders(row);
        let from = match file.archive {
            Some(archive) => holders.contains(&archive).then_some(archive),
            None => holders.last().copied().filter(|_| self.catalogue.sees(row)),
        };
        Ok((holders, from.context(Fault::NotFound)?))
    }

    /// Returns the files that `file` is read among. A file that the game sees in another version, or not at all, is read
    /// from its archive alone.
    pub fn source(&self, file: &File) -> Result<Source<'_>> {
        let row = self.row(file)?;
        self.source_of(self.apart(file.archive, row))
    }

    /// Returns the files of one archive alone, or of the game.
    pub fn source_of(&self, archive: Option<usize>) -> Result<Source<'_>> {
        match archive {
            Some(archive) => self.replaced.get(&archive, || self.game.alone(archive)).map(Source::Alone),
            None => Ok(Source::Game(self.game())),
        }
    }

    /// Returns what `read` makes of an asset.
    pub fn asset<T>(&self, file: &File, read: impl FnOnce(&mut dyn Reader, &str) -> Result<T>) -> Result<T> {
        read(&mut *self.source(file)?.reader(), &file.path)
    }

    /// Returns what `read` makes of the bytes at `path`, which is that of `file` or of one that it is stored in.
    pub fn bytes_at<T>(&self, file: &File, path: &str, read: impl FnOnce(&mut dyn Bytes) -> Result<T>) -> Result<T> {
        let source = self.source(file)?;
        let (mut read, mut made) = (Some(read), None);
        source.reader().bytes(path, &mut |bytes| {
            made = read.take().map(|read| read(bytes)).transpose()?;
            Ok(())
        })?;
        made.context(Fault::NotFound)
    }
}
