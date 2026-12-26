// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A texture as pixels.

use crate::kind::Kind;
use crate::library::{File, Library};
use crate::packet::packet;
use anyhow::{Context, Result};
use serde::Serialize;
use tessitura::{Format, Image};
use urtext_unreal::{Game, OnDisk, ReadAt, Streams, Texture, Worker};

/// The longest side of a picture, in pixels.
const PICTURE_SIDE: u32 = 4096;
/// The longest side of a thumbnail, in pixels.
const THUMBNAIL_SIDE: u32 = 256;

/// The header of a picture. Its pixels follow as RGBA, a byte each.
#[derive(Serialize)]
struct Picture {
    width: u32,
    height: u32,
    /// The size of the whole texture, of which the picture may be a smaller level.
    full: [u32; 2],
    format: String,
}

/// The header of a thumbnail. The pixels of a texture follow.
#[derive(Serialize)]
pub struct Thumbnail {
    kind: Kind,
    width: u32,
    height: u32,
}

impl Thumbnail {
    pub fn of(kind: Kind) -> Self {
        Self { kind, width: 0, height: 0 }
    }
}

impl Library {
    /// Returns the packet of a [`Picture`].
    pub fn picture(&self, file: &File) -> Result<Vec<u8>> {
        let source = self.source(file)?;
        let mut worker = Worker::default();
        let mut loaded = source.package(&file.path, &mut worker)?.context("This file is not mounted.")?.load()?;
        let texture = loaded.package.find(Texture::read)?.context("No texture levels")?;
        let full = texture.levels.first().map(|level| [level.width, level.height]).context("No texture levels")?;
        let image = decode(&texture, &mut loaded.streams, PICTURE_SIDE)?;
        let Image { width, height, rgba } = image.context("No installed mip at or below 4096 pixels.")?;
        packet(&Picture { width, height, full, format: texture.format }, &rgba)
    }
}

/// Returns the packet of a [`Thumbnail`].
pub fn thumbnail(game: &Game<OnDisk>, path: &str) -> Result<Vec<u8>> {
    let mut worker = Worker::default();
    let opened = game.package(path, &mut worker)?.context("This file is not mounted.")?;
    let kind = Kind::of_package(&opened.header);
    if kind != Kind::Texture {
        return packet(&Thumbnail::of(kind), &[]);
    }
    let mut loaded = opened.load()?;
    let texture = loaded.package.find(Texture::read)?;
    let image = texture.map(|texture| decode(&texture, &mut loaded.streams, THUMBNAIL_SIDE)).transpose()?.flatten();
    match image {
        Some(Image { width, height, rgba }) => packet(&Thumbnail { kind, width, height }, &rgba),
        None => packet(&Thumbnail::of(kind), &[]),
    }
}

/// Decodes the largest installed level of `texture` whose sides are at most `side` pixels.
pub fn decode<S: ReadAt>(texture: &Texture, streams: &mut Streams<'_, S>, side: u32) -> Result<Option<Image>> {
    let format = texture.dxgi().and_then(Format::from_dxgi).context("Texture format not supported by Tessitura")?;
    for level in &texture.levels {
        let (width, height) = (level.width, level.height);
        if width.max(height) > side || width.min(height) == 0 {
            continue;
        }
        if let Some(pixels) = streams.pixels(level)? {
            return Ok(Some(format.decode(pixels, width, height)?));
        }
    }
    Ok(None)
}
