// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What each thread of an extraction does with a file.

use super::budget::Budget;
use super::glb::{self, Surface};
use super::output::{self, Writing};
use super::{image, Format, Job, Options, Picture, Problem};
use crate::assets::look::Look;
use crate::assets::model::Model;
use crate::engine::{Game, Reader};
use crate::fault::{Failure, Fault};
use crate::kind::Kind;
use crate::library::Library;
use crate::lock::lock;
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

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
    game: &'a dyn Game,
    to: &'a Path,
    options: Options,
    job: &'a Job,
    looks: Once<String, Arc<Look>>,
    /// Whether each texture could be written.
    pictures: Once<(String, Picture), Result<(), Failure>>,
    memory: Budget,
}

/// What a thread keeps from one file to the next.
struct Hand<'g> {
    reader: Box<dyn Reader + 'g>,
    piece: Vec<u8>,
}

impl<'a> Task<'a> {
    pub fn new(library: &'a Library, game: &'a dyn Game, to: &'a Path, options: Options, job: &'a Job) -> Self {
        let memory = Budget::new(MEMORY);
        Self { library, game, to, options, job, looks: Once::default(), pictures: Once::default(), memory }
    }

    /// Extracts files until none is left or the job is stopped.
    pub fn work(&self, paths: &[String], next: &AtomicUsize) {
        let mut hand = Hand { reader: self.game.reader(), piece: Vec::new() };
        while let Some(path) = paths.get(next.fetch_add(1, Relaxed)).filter(|_| !self.job.is_stopped()) {
            let ready = self.options.format == Format::Ready && self.library.naming().is_asset(path);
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
            self.job.problem(Problem { path: path.clone(), why: error.into(), original });
            self.job.done.fetch_add(1, Relaxed);
        }
    }

    /// Whether `error` ends the whole extraction, as on a full disk every other file would fail too.
    fn ends(&self, error: &anyhow::Error) -> bool {
        let kind = error.chain().find_map(|cause| cause.downcast_ref::<io::Error>()).map(io::Error::kind);
        if matches!(kind, Some(ErrorKind::StorageFull | ErrorKind::QuotaExceeded)) {
            self.job.fail(Fault::DiskFull.into());
        }
        self.job.is_stopped()
    }

    fn original(&self, path: &str, hand: &mut Hand) -> Result<()> {
        let mut found = false;
        for (_, path) in self.library.naming().stored(path) {
            let Hand { reader, piece } = hand;
            found |= reader.bytes(&path, &mut |member| {
                let (size, mut at) = (member.len(), 0);
                let mut file: Option<Writing> = None;
                while at < size || file.is_none() {
                    if self.job.is_stopped() {
                        bail!("stopped");
                    }
                    member.range(at, (size - at).min(PIECE) as usize, piece)?;
                    at += piece.len() as u64;
                    // The file is created once its first bytes are read, so one that cannot be read leaves nothing.
                    let file = match &mut file {
                        Some(file) => file,
                        none => none.insert(output::create(self.to, &path)?),
                    };
                    file.write_all(piece).context(Fault::FileUnwritten)?;
                    self.job.bytes.fetch_add(piece.len() as u64, Relaxed);
                }
                file.map_or(Ok(()), Writing::finish)
            })?;
        }
        found.then_some(()).context(Fault::NotFound)
    }

    fn ready(&self, path: &str, hand: &mut Hand) -> Result<()> {
        let reader = &mut *hand.reader;
        match reader.kind(path)? {
            Kind::Texture => self.picture(reader, path, self.options.textures),
            Kind::Mesh => {
                let model = reader.model(path)?;
                let to = self.named(path, "glb");
                let glb = glb::made(&to, &model, &self.surfaces(&model))?;
                let size = glb.size().context(Fault::LargeModel)?;
                self.create(&to, size, |file| glb.write_to(file))
            }
            Kind::Text => self.original(path, hand),
            _ => self.write(&self.named(path, "json"), &reader.json(path)?),
        }
    }

    /// Returns what each slot of a model that draws something is drawn with, once its picture is written.
    fn surfaces(&self, model: &Model) -> BTreeMap<u16, Surface> {
        let surface = |slot: u16| {
            let material = model.slots.get(usize::from(slot)).and_then(|slot| slot.material.as_deref());
            let look = material.map(|name| self.look(name)).unwrap_or_default();
            let texture = look.texture.as_deref().filter(|texture| self.shown(texture));
            Surface { picture: texture.map(|texture| self.named(texture, "png")), coverage: look.coverage }
        };
        let slots: BTreeSet<_> = model.parts.iter().map(|&(slot, _)| slot).collect();
        slots.into_iter().map(|slot| (slot, surface(slot))).collect()
    }

    /// Writes the texture at `path` for a model to show, in the version that lies beside the model if there is one. Returns
    /// whether it is there.
    fn shown(&self, path: &str) -> bool {
        let game = if self.game.holds(path) { self.game } else { self.library.game() };
        self.picture(&mut *game.reader(), path, Picture::Png).is_ok()
    }

    /// Writes a texture unless this extraction did so before.
    fn picture(&self, reader: &mut dyn Reader, path: &str, format: Picture) -> Result<()> {
        let made = || {
            let extension = if format == Picture::Png { "png" } else { "dds" };
            let written = image::made(reader, path, format, &self.memory)
                .and_then(|(bytes, _memory)| self.write(&self.named(path, extension), &bytes));
            written.map_err(|error| {
                self.ends(&error);
                Failure::from(error)
            })
        };
        once(&self.pictures, (path.to_owned(), format), made).map_err(Failure::into_error)
    }

    /// Returns the look of the material that the engine calls `name`.
    fn look(&self, name: &str) -> Arc<Look> {
        once(&self.looks, name.to_owned(), || Arc::new(self.library.game().reader().look(name)))
    }

    fn write(&self, path: &str, bytes: &[u8]) -> Result<()> {
        self.create(path, bytes.len(), |file| file.write_all(bytes))
    }

    fn create(&self, path: &str, size: usize, fill: impl FnOnce(&mut Writing) -> io::Result<()>) -> Result<()> {
        let mut file = output::create(self.to, path)?;
        fill(&mut file).context(Fault::FileUnwritten)?;
        file.finish()?;
        self.job.bytes.fetch_add(size as u64, Relaxed);
        Ok(())
    }

    /// Returns the path of what an asset is converted to. It keeps its own extension too if another file has or could take
    /// the short name.
    fn named(&self, path: &str, extension: &str) -> String {
        let short = self.library.naming().converted(path, extension);
        short.filter(|short| !self.library.holds(short)).unwrap_or_else(|| format!("{path}.{extension}"))
    }
}
