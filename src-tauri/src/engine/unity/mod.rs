// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Games made with Unity, which Urtext reads.
//!
//! Unity names an object by the file it lies in and a number, so Folio gives each asset a path: that of its asset bundle, or
//! else the file on disk that holds it, then its name and its class.

mod buffers;
mod classes;
mod document;
mod files;
mod hand;
mod index;
mod json;
mod kept;
mod material;
mod model;
mod motion;
mod reader;
mod scene;
mod texture;

use super::{Archive, Closed, Engine, Game, Given, Opened, Reader};
use crate::catalogue::{Listing, Naming};
use crate::hands::each_with;
use crate::input;
use anyhow::{anyhow, ensure, Context, Result};
use files::Found;
use index::Index;
use kept::Kept;
use std::sync::{Arc, OnceLock};
use std::thread;
use urtext_unity::files::Object;
use urtext_unity::{Asset, Handles, Indexer, OnDisk, Page, Refused, ScrambleTables, Worker};

/// The largest files of tables and of layouts Folio reads.
const TABLES_BYTES: u64 = 1 << 20;
const LAYOUTS_BYTES: u64 = 16 << 20;
/// How many times files are read again because one read after them says how their objects are laid out.
const ROUNDS: usize = 3;

pub struct Unity;

type Files = urtext_unity::Game<OnDisk>;

/// An open game, or one of its archives alone.
struct Opening {
    held: Arc<Held>,
    /// The number of the only archive to look in.
    only: Option<usize>,
}

struct Held {
    files: Files,
    index: Index,
    /// What draws the meshes of each file on disk, once a person asks for one.
    drawers: Vec<OnceLock<model::Drawers>>,
}

impl Engine for Unity {
    /// An archive is a file on disk that holds assets, whether or not it is one of Unity's own archives.
    fn open(&'static self, given: &Given) -> Result<Opened> {
        let mut indexer = Indexer::new(classes::wanted());
        if !given.keyfile.is_empty() {
            indexer = indexer.with_tables(tables(given.keyfile)?);
        }
        let found = files::below(given.folders)?;
        let mut kept = Kept::read(given);
        let trees = std::mem::take(&mut kept.trees);
        trees.supply(&layouts(given.mappings)?).context("Cannot read the type layouts")?;
        indexer = indexer.with_trees(trees);

        let pages = pages(&indexer, &found, &mut kept);
        let (mut held, mut archives, mut read) = (Vec::new(), Vec::new(), Vec::new());
        let handles = Handles::at_most(2 * thread::available_parallelism().map_or(1, usize::from));
        for (file, page) in found.into_iter().zip(pages) {
            match page {
                Ok(page) => {
                    held.push((OnDisk::closed(&file.path, file.bytes, &handles), page.clone()));
                    read.push((file, page));
                }
                Err(Refused::Magic) => {}
                Err(Refused::NoKey(_)) => archives.push(archive(file, Err(Closed::Locked))),
                Err(error) => archives.push(archive(file, Err(Closed::Failed(error.to_string())))),
            }
        }
        ensure!(!read.is_empty() || !archives.is_empty(), "No files of a Unity game found.");
        let files = indexer.game(held)?;
        kept::write(given, files.trees(), &read);

        let (index, listings) = Index::new(&files, &read)?;
        for (page, listing) in listings {
            archives.push(archive(read[page].0.clone(), Ok(listing)));
        }
        let drawers = read.iter().map(|_| OnceLock::new()).collect();
        let game = Opening { held: Arc::new(Held { files, index, drawers }), only: None };
        Ok(Opened { game: Box::new(game), archives })
    }
}

fn archive(file: Found, held: Result<Listing, Closed>) -> Archive {
    let name = file.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let folder = file.path.parent().unwrap_or(&file.path).to_string_lossy().into_owned();
    Archive { folder, name, bytes: Some(file.bytes), held }
}

/// Reads the page of each file that is not kept from before. Any that lacked a layout that another file holds is read again.
fn pages(indexer: &Indexer, found: &[Found], kept: &mut Kept) -> Vec<Result<Page, Refused>> {
    let read = |worker: &mut Worker, file: &Found| {
        let source = OnDisk::open(&file.path)?;
        indexer.page(&file.name(), &source, worker)
    };
    let mut pages: Vec<_> =
        found.iter().map(|file| kept.page(file).filter(|page| indexer.is_current(page)).map(Ok)).collect();
    for round in 0..ROUNDS {
        let stale = |page: &Option<Result<Page, Refused>>| match page {
            Some(Ok(page)) => round > 0 && !indexer.is_current(page),
            Some(Err(_)) => false,
            None => true,
        };
        let left: Vec<usize> = (0..pages.len()).filter(|&at| stale(&pages[at])).collect();
        if left.is_empty() {
            break;
        }
        let made = each_with(&left, Worker::default, |worker, &at| read(worker, &found[at]));
        left.into_iter().zip(made).for_each(|(at, page)| pages[at] = Some(page));
    }
    pages.into_iter().map(|page| page.unwrap_or(Err(Refused::Magic))).collect()
}

/// Reads the tables that a game scrambled its archives by. No error quotes the file.
fn tables(path: &str) -> Result<ScrambleTables> {
    let unreadable = "Cannot read the key file";
    let bytes = input::read(path, TABLES_BYTES, unreadable, "The key file is larger than 1 MB.")?;
    let text = std::str::from_utf8(&bytes).context(unreadable)?;
    text.trim_start_matches('\u{feff}')
        .parse()
        .map_err(|_| anyhow!("Invalid key file. This game needs scramble tables in hexadecimal digits."))
}

fn layouts(path: &str) -> Result<String> {
    if path.is_empty() {
        return Ok(String::new());
    }
    let unreadable = "Cannot read the type layouts";
    let bytes = input::read(path, LAYOUTS_BYTES, unreadable, "The type layouts are larger than 16 MB.")?;
    String::from_utf8(bytes).context(unreadable)
}

impl Opening {
    fn asset(&self, path: &str) -> Option<Asset<'_>> {
        let at = self.held.index.find(path, self.only)?;
        self.held.files.catalogue().asset(at as usize)
    }
}

impl Game for Opening {
    fn naming(&self) -> &'static dyn Naming {
        &classes::Assets
    }

    fn holds(&self, path: &str) -> bool {
        self.held.index.find(path, self.only).is_some()
    }

    /// An asset has no name but its path.
    fn named(&self, name: &str) -> Option<String> {
        self.held.index.find(name, None).map(|_| name.to_owned())
    }

    fn alone(&self, archive: usize) -> Result<Arc<dyn Game>> {
        Ok(Arc::new(Self { held: self.held.clone(), only: Some(archive) }))
    }

    fn reader(&self) -> Box<dyn Reader + '_> {
        Box::new(hand::Hand::new(self))
    }
}

/// Returns the number of the class of `object` in `file`.
fn class(file: &urtext_unity::Opened, object: &Object) -> i32 {
    file.file().kinds()[object.kind as usize].class
}

const LAYOUTS: &str = "This game leaves out how its assets are stored. Choose a file of type layouts in its settings";

/// Returns an error as a person is told it. Where a setting of the game may help, that comes first.
fn advised(error: Refused) -> anyhow::Error {
    match error {
        Refused::NoLayoutOf(_) => anyhow!("{LAYOUTS}: {error}"),
        error => error.into(),
    }
}
