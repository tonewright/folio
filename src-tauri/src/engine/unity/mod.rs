// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Games made with Unity, which Urtext reads.
//!
//! Unity names an object by the file it lies in and a number, so Folio gives each asset a path: that of its asset bundle, or
//! else the file on disk that holds it, then its name and its class.

mod buffers;
mod called;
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
mod wearer;

use super::told::{told, Told};
use super::{Archive, Closed, Engine, Game, Given, Opened, Reader};
use crate::catalogue::{Listing, Naming};
use crate::fault::Fault;
use crate::hands::each_with;
use crate::input;
use anyhow::{ensure, Context, Result};
use called::Called;
use files::Found;
use index::{At, Index};
use kept::Kept;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::thread;
use urtext_unity::{Asset, Handles, Indexer, OnDisk, Page, Refused, ScrambleTables, Worker};

/// The largest files of tables and of layouts Folio reads.
const TABLES_BYTES: u64 = 1 << 20;
const LAYOUTS_BYTES: u64 = 16 << 20;
/// How many times files are read again because one read after them says how their objects are laid out.
const ROUNDS: usize = 3;
/// What is wrong where Folio does not know how an object is laid out.
const LAYOUTS: Fault = Fault::NeedsLayouts;

pub struct Unity;

type Files = urtext_unity::Game<OnDisk>;

/// An open game, or one of its archives alone.
struct Opening {
    held: Arc<Held>,
    /// The number of the only archive to look in.
    only: Option<usize>,
}

/// The renderer that draws each mesh.
type Drawers = HashMap<At, At>;

struct Held {
    files: Files,
    index: Index,
    /// What draws the meshes of each file on disk, once a person asks for one.
    drawers: Vec<OnceLock<Drawers>>,
    /// The meshes and the models by name, once one is looked for.
    called: OnceLock<Called>,
}

impl Held {
    fn asset(&self, at: At) -> Option<Asset<'_>> {
        self.files.catalogue().asset(at as usize)
    }

    /// Returns the path of an asset, if a person sees it.
    fn path(&self, at: At) -> Option<String> {
        self.index.path(self.files.catalogue(), at)
    }

    /// Returns the path of an asset, and what tells it from another of that path if the game sees that one there.
    fn exact(&self, at: At) -> Option<String> {
        self.path(at).map(|path| if self.index.find(&path, None) == Some(at) { path } else { index::exact(&path, at) })
    }

    fn called(&self) -> &Called {
        self.called.get_or_init(|| Called::new(self.files.catalogue()))
    }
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
        trees.supply(&layouts(given.mappings)?).context(Fault::LayoutsUnread)?;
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
                Err(error) => archives.push(archive(file, Err(Closed::Failed(told(error.into(), LAYOUTS))))),
            }
        }
        ensure!(!read.is_empty() || !archives.is_empty(), Fault::NoUnityFiles);
        let files = indexer.game(held).map_err(|error| told(error.into(), LAYOUTS))?;
        kept::write(given, files.trees(), &read);

        let (index, listings) = Index::new(&files, &read)?;
        for (page, listing) in listings {
            archives.push(archive(read[page].0.clone(), Ok(listing)));
        }
        let drawers = read.iter().map(|_| OnceLock::new()).collect();
        let game = Opening { held: Arc::new(Held { files, index, drawers, called: OnceLock::new() }), only: None };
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
    let bytes = input::read(path, TABLES_BYTES, Fault::KeysUnread, Fault::KeysLarge)?;
    let text = std::str::from_utf8(&bytes).context(Fault::KeysTables)?;
    text.trim_start_matches('\u{feff}').parse().ok().context(Fault::KeysTables)
}

fn layouts(path: &str) -> Result<String> {
    if path.is_empty() {
        return Ok(String::new());
    }
    let bytes = input::read(path, LAYOUTS_BYTES, Fault::LayoutsUnread, Fault::LayoutsLarge)?;
    String::from_utf8(bytes).context(Fault::LayoutsUnread)
}

impl Opening {
    /// Whether an asset is the one at its path in the archive that is open alone, or else in the game.
    fn sees(&self, at: At) -> bool {
        let find = |path: &String, archive| self.held.index.find(path, archive);
        self.held.path(at).is_some_and(|path| find(&path, self.only).or_else(|| find(&path, None)) == Some(at))
    }

    fn asset(&self, path: &str) -> Option<Asset<'_>> {
        self.held.asset(self.held.index.find(path, self.only)?)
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
        Box::new(Told { reader: hand::Hand::new(self), layouts: LAYOUTS })
    }
}
