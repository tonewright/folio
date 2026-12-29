// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An animation, posed for a model a part at a time.

use super::Viewer;
use crate::fault::Fault;
use crate::library::File;
use crate::packet::packet;
use anyhow::{ensure, Result};
use serde::Serialize;

/// The most samples given by one call.
const MOST: usize = 64;

/// The header of some samples. The matrices follow: for each sample and each bone twelve floats, the rows of the matrix from
/// where the bone rests to where it is.
#[derive(Serialize)]
struct Header {
    /// Samples a second.
    rate: f32,
    /// How many the whole animation has. The last is the end.
    samples: usize,
}

impl Viewer {
    /// Returns the packet of a [`Header`] with at most `count` samples of `animation` from `first` on.
    pub fn motion(&self, model: &File, animation: &File, first: usize, count: usize) -> Result<Vec<u8>> {
        let bones = self.bones.get(model, || self.library.asset(model, |reader, path| reader.bones(path)))?;
        ensure!(!bones.is_empty(), Fault::NoBones);
        let samples = first..first.saturating_add(count.min(MOST));
        let motion = self.library.asset(animation, |reader, path| reader.motion(path, &bones, samples))?;
        let held = motion.matrices(&bones)?;
        let bytes: Vec<u8> = held.iter().flat_map(|v| v.to_le_bytes()).collect();
        packet(&Header { rate: motion.rate, samples: motion.samples }, &bytes)
    }
}
