// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Gives what Urtext refuses to read the fault that a person is told, for every engine alike.

use super::{Bytes, ReadTexture, Reader};
use crate::assets::buffers::Buffers;
use crate::assets::document::Document;
use crate::assets::look::Look;
use crate::assets::material::Parameters;
use crate::assets::model::{Bone, Model};
use crate::assets::motion::{Motion, Rig};
use crate::assets::Import;
use crate::fault::Fault;
use crate::kind::Kind;
use anyhow::{Error, Result};
use std::ops::Range;
use urtext_unreal::Refused;

/// Returns an error with its fault, unless it has one. `layouts` is that of a game whose setting for how its objects are laid
/// out is missing or wrong.
pub fn told(error: Error, layouts: Fault) -> Error {
    if error.downcast_ref::<Fault>().is_some() {
        return error;
    }
    let Some(refused) = error.chain().find_map(|cause| cause.downcast_ref()) else { return error };
    let fault = match refused {
        Refused::NoLayouts | Refused::NoLayoutOf(_) => layouts,
        Refused::Unsure => Fault::NeedsPreset,
        Refused::NoKey(_) | Refused::WrongKey => Fault::NeedsKey,
        Refused::Missing(_) => Fault::NeedsFile,
        Refused::Version(_) | Refused::Compression(_) | Refused::Unsupported(_) => Fault::UnsupportedFile,
        Refused::Io(_) => Fault::FileUnread,
        _ => Fault::DamagedFile,
    };
    error.context(fault)
}

/// A reader whose every error has its fault.
pub struct Told<R> {
    pub reader: R,
    /// As [`told`] takes it.
    pub layouts: Fault,
}

impl<R: Reader> Told<R> {
    fn ask<T>(&mut self, read: impl FnOnce(&mut R) -> Result<T>) -> Result<T> {
        read(&mut self.reader).map_err(|error| told(error, self.layouts))
    }
}

impl<R: Reader> Reader for Told<R> {
    fn kind(&mut self, path: &str) -> Result<Kind> {
        self.ask(|reader| reader.kind(path))
    }

    fn class(&mut self, path: &str) -> Result<Option<String>> {
        self.ask(|reader| reader.class(path))
    }

    fn bytes(&mut self, path: &str, read: &mut dyn FnMut(&mut dyn Bytes) -> Result<()>) -> Result<bool> {
        self.ask(|reader| reader.bytes(path, read))
    }

    fn size(&mut self, path: &str) -> Result<Option<u64>> {
        self.ask(|reader| reader.size(path))
    }

    fn texture(&mut self, path: &str, read: ReadTexture<'_>) -> Result<()> {
        self.ask(|reader| reader.texture(path, read))
    }

    fn model(&mut self, path: &str) -> Result<Model> {
        self.ask(|reader| reader.model(path))
    }

    fn buffers(&mut self, path: &str) -> Result<Vec<Buffers>> {
        self.ask(|reader| reader.buffers(path))
    }

    fn bones(&mut self, path: &str) -> Result<Vec<Bone>> {
        self.ask(|reader| reader.bones(path))
    }

    fn look(&mut self, name: &str) -> Look {
        self.reader.look(name)
    }

    fn material(&mut self, path: &str) -> Result<Parameters> {
        self.ask(|reader| reader.material(path))
    }

    fn document(&mut self, path: &str) -> Result<Document> {
        self.ask(|reader| reader.document(path))
    }

    fn json(&mut self, path: &str) -> Result<Vec<u8>> {
        self.ask(|reader| reader.json(path))
    }

    fn uses(&mut self, path: &str) -> Result<Vec<Import>> {
        self.ask(|reader| reader.uses(path))
    }

    fn rig(&mut self, path: &str) -> Result<Option<Rig>> {
        self.ask(|reader| reader.rig(path))
    }

    fn motion(&mut self, path: &str, bones: &[Bone], samples: Range<usize>) -> Result<Motion> {
        self.ask(|reader| reader.motion(path, bones, samples))
    }
}
