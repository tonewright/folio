// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads one file of an open game.

use super::{File, Library, NOT_MOUNTED};
use anyhow::{Context, Result};
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::{Game, Loaded, OnDisk, Opened, Worker};

/// Opens the package at `path`.
pub fn opened<'w>(game: &'w Game<OnDisk>, path: &str, worker: &'w mut Worker) -> Result<Opened<'w, OnDisk>> {
    game.package(path, worker)?.context(NOT_MOUNTED)
}

impl Library {
    /// Returns what `read` makes of a package.
    pub fn package<T>(&self, file: &File, read: impl FnOnce(&mut Loaded<'_, OnDisk>) -> Result<T>) -> Result<T> {
        let source = self.source(file)?;
        let mut worker = Worker::default();
        read(&mut opened(&source, &file.path, &mut worker)?.load()?)
    }

    /// Returns what `read` makes of the bytes at `path`, which is that of `file` or of one of its parts.
    pub fn bytes_at<T>(&self, file: &File, path: &str, read: impl FnOnce(&mut dyn Ranges) -> Result<T>) -> Result<T> {
        let source = self.source(file)?;
        let mut reader = Reader::default();
        read(&mut source.files().member(path, &mut reader)?.context(NOT_MOUNTED)?)
    }
}
