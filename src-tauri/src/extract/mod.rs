// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Writes files of the open game to a folder.
//!
//! Reading and unpacking a file takes far less time than Windows takes to create one, so each thread takes a file from its
//! archive to the disk alone, and there are as many as there are cores.

mod budget;
mod glb;
mod image;
mod job;
mod json;
mod output;
mod picks;
mod space;
mod task;

pub use job::{Job, Jobs, Progress, Summary};
pub use output::show;
pub use picks::{measure, Measured, Pick};

use crate::library::Library;
use anyhow::{ensure, Result};
use job::Problem;
use serde::Deserialize;
use std::path::Path;
use std::sync::atomic::AtomicUsize;
use std::thread;
use std::time::{Duration, Instant};
use task::Task;

/// How often progress is told.
const TOLD: Duration = Duration::from_millis(150);
/// How often Folio looks whether the game was started.
const LOOKED: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// The files as the game has them.
    Original,
    /// Textures as pictures, meshes as `.glb` and other packages as `.json`.
    Ready,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Picture {
    #[default]
    Png,
    /// The texture's own pixels with every level, not encoded again.
    Dds,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Options {
    pub format: Format,
    /// The format of textures that are extracted for themselves. Those of a mesh are always `.png`.
    #[serde(default)]
    pub textures: Picture,
}

/// Extracts `picks` to the folder `to`, and calls `tell` with how far it is a few times a second. A file that fails is noted,
/// and the others go on. It fails if the game is started or the disk is full.
pub fn extract(
    library: &Library,
    picks: &[Pick],
    to: &Path,
    options: Options,
    job: &Job,
    mut tell: impl FnMut(Progress),
) -> Result<Summary> {
    ensure!(to.is_dir(), "Choose a folder to extract to.");
    ensure!(!library.is_near(to), "Choose a folder outside the game’s folders.");
    let groups = picks::files(library, picks)?;
    let files = groups.iter().map(|group| group.paths.len()).sum();
    ensure!(files > 0, "There is nothing to extract.");
    if options.format == Format::Original {
        let needed = measure(library, picks)?.total.bytes;
        ensure!(output::free(to).is_none_or(|free| free >= needed), "There is not enough free space on this disk.");
    }
    for group in &groups {
        let source = library.source_of(group.archive)?;
        let task = Task::new(library, &source, to, options, job);
        let next = AtomicUsize::new(0);
        let teller = thread::current();
        let work = || {
            task.work(&group.paths, &next);
            teller.unpark();
        };
        thread::scope(|scope| {
            // One core is left for whoever browses meanwhile.
            let hands =
                thread::available_parallelism().map_or(1, usize::from).saturating_sub(1).clamp(1, group.paths.len());
            let hands: Vec<_> = (0..hands).map(|_| scope.spawn(work)).collect();
            let mut looked = Instant::now();
            while hands.iter().any(|hand| !hand.is_finished()) {
                thread::park_timeout(TOLD);
                tell(job.progress(files));
                if looked.elapsed() > LOOKED {
                    looked = Instant::now();
                    library.ensure_closed().unwrap_or_else(|error| job.fail(error));
                }
            }
        });
        if job.is_stopped() {
            break;
        }
    }
    let summary = job.ended(files)?;
    tell(summary.progress.clone());
    Ok(summary)
}
