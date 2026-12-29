// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An extraction that runs: how far it is, what went wrong, and what stops it.

use crate::fault::Failure;
use crate::lock::lock;
use anyhow::Result;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// The most problems that are listed. All are counted.
const LISTED: usize = 1_000;
/// How long Folio waits for an extraction to end before it closes.
const CLOSING: Duration = Duration::from_secs(5);

/// How far an extraction is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub files: usize,
    pub done: usize,
    /// The bytes written so far.
    pub bytes: u64,
    /// The number of files that were not extracted as they were asked for.
    pub problems: usize,
}

/// A file that was not extracted as it was asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub path: String,
    pub why: Failure,
    /// Whether its original files were written in its place.
    pub original: bool,
}

/// What an extraction did.
#[derive(Debug, Serialize)]
pub struct Summary {
    #[serde(flatten)]
    pub progress: Progress,
    pub stopped: bool,
    pub listed: Vec<Problem>,
}

/// An extraction that runs. Another thread can stop it.
#[derive(Default)]
pub struct Job {
    stopped: AtomicBool,
    pub done: AtomicUsize,
    pub bytes: AtomicU64,
    problems: AtomicUsize,
    listed: Mutex<Vec<Problem>>,
    /// Why the whole extraction cannot go on.
    failure: Mutex<Option<anyhow::Error>>,
}

impl Job {
    /// Stops the extraction. Files that are written in part are removed.
    pub fn stop(&self) {
        self.stopped.store(true, Relaxed);
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Relaxed)
    }

    pub fn fail(&self, error: anyhow::Error) {
        lock(&self.failure).get_or_insert(error);
        self.stop();
    }

    pub fn problem(&self, problem: Problem) {
        self.problems.fetch_add(1, Relaxed);
        let mut listed = lock(&self.listed);
        if listed.len() < LISTED {
            listed.push(problem);
        }
    }

    pub fn progress(&self, files: usize) -> Progress {
        let (done, problems) = (self.done.load(Relaxed), self.problems.load(Relaxed));
        Progress { files, done, bytes: self.bytes.load(Relaxed), problems }
    }

    /// Returns what was done of `files`, or why the extraction could not go on.
    pub fn ended(&self, files: usize) -> Result<Summary> {
        if let Some(error) = lock(&self.failure).take() {
            return Err(error);
        }
        let listed = std::mem::take(&mut *lock(&self.listed));
        Ok(Summary { progress: self.progress(files), stopped: self.is_stopped(), listed })
    }
}

/// The place for the one extraction that runs at a time.
#[derive(Default)]
pub struct Jobs {
    running: Mutex<Option<Arc<Job>>>,
    ended: Condvar,
}

/// An extraction in its place, which is free again when this is dropped.
pub struct Running<'a> {
    jobs: &'a Jobs,
    pub job: Arc<Job>,
}

impl Jobs {
    /// Takes the place for a new extraction, or returns `None` while another runs. One that was stopped may still be on its
    /// last files, so this waits for it.
    pub fn start(&self) -> Option<Running<'_>> {
        let stopped = |running: &mut Option<Arc<Job>>| running.as_ref().is_some_and(|job| job.is_stopped());
        let mut running = self.ended.wait_while(lock(&self.running), stopped).unwrap_or_else(PoisonError::into_inner);
        if running.is_some() {
            return None;
        }
        let job = running.insert(Arc::default()).clone();
        Some(Running { jobs: self, job })
    }

    /// Stops the extraction that runs, if one does.
    pub fn stop(&self) {
        if let Some(job) = &*lock(&self.running) {
            job.stop();
        }
    }

    /// Stops the extraction that runs and waits a while for it to end, so that Folio leaves no file written in part as it
    /// closes.
    pub fn finish(&self) {
        self.stop();
        let ended = self.ended.wait_timeout_while(lock(&self.running), CLOSING, |running| running.is_some());
        drop(ended);
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        *lock(&self.jobs.running) = None;
        self.jobs.ended.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_extraction_waits_for_a_stopped_one_but_not_for_one_that_runs() {
        let jobs = Jobs::default();
        let first = jobs.start().unwrap();
        assert!(jobs.start().is_none());
        jobs.stop();
        std::thread::scope(|scope| {
            let next = scope.spawn(|| jobs.start().is_some_and(|next| !next.job.is_stopped()));
            drop(first);
            assert!(next.join().unwrap());
        });
        jobs.finish();
        assert!(jobs.start().is_some());
    }
}
