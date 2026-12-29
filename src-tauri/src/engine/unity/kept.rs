// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What was found out about a game's files, kept so that it opens faster the next time. It holds the names of the assets, and
//! neither their content nor a key.

use super::files::Found;
use crate::engine::Given;
use crate::whole;
use std::collections::HashMap;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use urtext_unity::{Page, Trees};

/// The start of the file. The last character is the version of its form.
const MARK: &[u8; 8] = b"FolioUn1";

#[derive(Default)]
pub struct Kept {
    pub trees: Trees,
    /// The page of each file by its path, with its size and the time it was changed.
    pages: HashMap<String, (u64, u64, Page)>,
}

fn place(given: &Given) -> Option<PathBuf> {
    let mut name = DefaultHasher::new();
    given.folders.hash(&mut name);
    Some(given.kept?.join("unity").join(format!("{:016x}.index", name.finish())))
}

impl Kept {
    /// Reads what is kept of a game. What is missing or damaged is as if nothing were kept.
    pub fn read(given: &Given) -> Self {
        place(given).and_then(|at| fs::read(at).ok()).and_then(|bytes| parse(&bytes)).unwrap_or_default()
    }

    /// Returns the page of a file, unless the file has changed.
    pub fn page(&mut self, file: &Found) -> Option<Page> {
        let (bytes, changed, page) = self.pages.remove(&*file.path.to_string_lossy())?;
        (bytes == file.bytes && changed == file.changed).then_some(page)
    }
}

/// Keeps what was `read` of a game for the next time. If that fails, the next time is as slow as this one.
pub fn write(given: &Given, trees: &Trees, read: &[(Found, Page)]) {
    let Some(place) = place(given) else { return };
    let mut bytes = MARK.to_vec();
    let mut put = |held: &[u8]| {
        bytes.extend((held.len() as u64).to_le_bytes());
        bytes.extend(held);
    };
    put(&trees.bytes());
    for (file, page) in read {
        put(file.path.to_string_lossy().as_bytes());
        put(&[file.bytes.to_le_bytes(), file.changed.to_le_bytes()].concat());
        put(page.bytes());
    }
    if fs::read(&place).is_ok_and(|held| held == bytes) {
        return;
    }
    let _ = whole::write(&place, &bytes);
}

fn parse(bytes: &[u8]) -> Option<Kept> {
    let mut left = bytes.strip_prefix(MARK)?;
    let mut next = || {
        let (len, rest) = left.split_first_chunk()?;
        let (held, rest) = rest.split_at_checked(usize::try_from(u64::from_le_bytes(*len)).ok()?)?;
        left = rest;
        Some(held)
    };
    let mut kept = Kept { trees: Trees::saved(next()?).ok()?, ..Kept::default() };
    while let Some(path) = next() {
        let [size, changed] = <[[u8; 8]; 2]>::try_from(next()?.as_chunks().0).ok()?.map(u64::from_le_bytes);
        let page = Page::saved(next()?).ok()?;
        kept.pages.insert(String::from_utf8(path.to_vec()).ok()?, (size, changed, page));
    }
    Some(kept)
}
