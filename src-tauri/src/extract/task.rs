// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What each thread of an extraction does with a file.

use super::budget::Budget;
use super::output::{self, Writing};
use super::{glb, image, json, Format, Job, Options, Picture, Problem};
use crate::advice::told;
use crate::assets::look::{look, Look};
use crate::assets::model::Model;
use crate::kind::Kind;
use crate::library::{opened, Library, NOT_MOUNTED};
use crate::lock::lock;
use crate::names::{is_package, stored};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::names::package_stem;
use urtext_unreal::{Game, OnDisk, Worker};

/// How much of a file is held at a time.
const PIECE: u64 = 16 << 20;
/// The most memory that pictures and models take at once.
const MEMORY: usize = 3 << 30;

/// Results by name, each made once. Whoever asks for one that another thread makes waits for it.
type Once<K, V> = Mutex<HashMap<K, Arc<OnceLock<V>>>>;

fn once<K: Eq + std::hash::Hash, V: Clone>(held: &Once<K, V>, key: K, make: impl FnOnce() -> V) -> V {
    let place = lock(held).entry(key).or_default().clone();
    place.get_or_init(make).clone()
}

pub struct Task<'a> {
    library: &'a Library,
    /// The files to extract from.
    game: &'a Game<OnDisk>,
    to: &'a Path,
    options: Options,
    job: &'a Job,
    looks: Once<String, Arc<Look>>,
    /// Whether each texture could be written.
    pictures: Once<(String, Picture), Result<(), String>>,
    memory: Budget,
}

/// What a thread keeps from one file to the next.
#[derive(Default)]
struct Hand {
    reader: Reader,
    worker: Worker,
    piece: Vec<u8>,
}

impl<'a> Task<'a> {
    pub fn new(library: &'a Library, game: &'a Game<OnDisk>, to: &'a Path, options: Options, job: &'a Job) -> Self {
        let memory = Budget::new(MEMORY);
        Self { library, game, to, options, job, looks: Once::default(), pictures: Once::default(), memory }
    }

    /// Extracts files until none is left or the job is stopped.
    pub fn work(&self, paths: &[String], next: &AtomicUsize) {
        let mut hand = Hand::default();
        while let Some(path) = paths.get(next.fetch_add(1, Relaxed)).filter(|_| !self.job.is_stopped()) {
            let ready = self.options.format == Format::Ready && is_package(path);
            let converted = if ready { self.ready(path, &mut hand) } else { self.original(path, &mut hand) };
            let Err(error) = converted else {
                self.job.done.fetch_add(1, Relaxed);
                continue;
            };
            if self.ends(&error) {
                return;
            }
            // What cannot be converted is still worth having.
            let original = ready && self.original(path, &mut hand).map_err(|error| self.ends(&error)).is_ok();
            if self.job.is_stopped() {
                return;
            }
            self.job.problem(Problem { path: path.clone(), why: told(&error), original });
            self.job.done.fetch_add(1, Relaxed);
        }
    }

    /// Whether `error` ends the whole extraction, as on a full disk every other file would fail too.
    fn ends(&self, error: &anyhow::Error) -> bool {
        let kind = error.chain().find_map(|cause| cause.downcast_ref::<io::Error>()).map(io::Error::kind);
        if matches!(kind, Some(ErrorKind::StorageFull | ErrorKind::QuotaExceeded)) {
            self.job.fail(anyhow::anyhow!("The disk is full."));
        }
        self.job.is_stopped()
    }

    fn original(&self, path: &str, hand: &mut Hand) -> Result<()> {
        let mut found = false;
        for (_, path) in stored(path) {
            let Some(mut member) = self.game.files().member(&path, &mut hand.reader)? else { continue };
            found = true;
            let (size, mut at) = (member.len(), 0);
            let mut file: Option<Writing> = None;
            while at < size || file.is_none() {
                if self.job.is_stopped() {
                    bail!("stopped");
                }
                member.range(at, (size - at).min(PIECE) as usize, &mut hand.piece)?;
                at += hand.piece.len() as u64;
                // The file is created once its first bytes are read, so one that cannot be read leaves nothing.
                let file = match &mut file {
                    Some(file) => file,
                    none => none.insert(output::create(self.to, &path)?),
                };
                file.write_all(&hand.piece)?;
                self.job.bytes.fetch_add(hand.piece.len() as u64, Relaxed);
            }
            file.map_or(Ok(()), Writing::finish)?;
        }
        found.then_some(()).context(NOT_MOUNTED)
    }

    fn ready(&self, path: &str, hand: &mut Hand) -> Result<()> {
        let opened = opened(self.game, path, &mut hand.worker)?;
        match Kind::of_package(&opened.header) {
            Kind::Texture => self.picture(self.game, path, self.options.textures),
            Kind::Mesh => {
                let model = Model::read(&mut opened.load()?, true)?;
                let glb = glb::made(self, path, &model)?;
                let size = glb.size().context("This model is too large.")?;
                self.create(&self.named(path, "glb"), size, |file| glb.write_to(file))
            }
            _ => self.write(&self.named(path, "json"), &json::written(&opened.load()?.package)?),
        }
    }

    /// Writes the texture at `path` for a model to show, in the version that lies beside the model if there is one. Returns
    /// whether it is there.
    pub fn shown(&self, path: &str) -> bool {
        let beside = self.game.files().member(path, &mut Reader::default()).is_ok_and(|held| held.is_some());
        let game = if beside { self.game } else { self.library.game() };
        self.picture(game, path, Picture::Png).is_ok()
    }

    /// Writes a texture unless this extraction did so before.
    fn picture(&self, game: &Game<OnDisk>, path: &str, format: Picture) -> Result<()> {
        let made = || {
            let extension = if format == Picture::Png { "png" } else { "dds" };
            let written = image::made(game, path, format, &self.memory)
                .and_then(|(bytes, _memory)| self.write(&self.named(path, extension), &bytes));
            written.map_err(|error| {
                self.ends(&error);
                told(&error)
            })
        };
        once(&self.pictures, (path.to_owned(), format), made).map_err(anyhow::Error::msg)
    }

    /// Returns the look of the material that the engine calls `name`.
    pub fn look(&self, name: &str) -> Arc<Look> {
        once(&self.looks, name.to_owned(), || Arc::new(look(self.library, name)))
    }

    fn write(&self, path: &str, bytes: &[u8]) -> Result<()> {
        self.create(path, bytes.len(), |file| file.write_all(bytes))
    }

    fn create(&self, path: &str, size: usize, fill: impl FnOnce(&mut Writing) -> io::Result<()>) -> Result<()> {
        let mut file = output::create(self.to, path)?;
        fill(&mut file)?;
        file.finish()?;
        self.job.bytes.fetch_add(size as u64, Relaxed);
        Ok(())
    }

    /// Returns the path of what a package is converted to. It keeps its own extension too if it is a level, which can have
    /// the name of another package, or if the game holds a file of the other name.
    pub fn named(&self, path: &str, extension: &str) -> String {
        let level = path.to_ascii_lowercase().ends_with(".umap");
        let short = package_stem(path).filter(|_| !level).map(|stem| format!("{stem}.{extension}"));
        short.filter(|short| !self.library.holds(short)).unwrap_or_else(|| format!("{path}.{extension}"))
    }
}
