// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A texture as pixels, or as the levels that a game stores.

use anyhow::{Context, Result};
use tessitura::{Format, Image};
use urtext_unreal::{Package, ReadAt, Streams, Texture};

/// What a person is told of a texture that has none to show.
pub const NO_LEVELS: &str = "This texture holds no picture";

/// Levels of a texture as the game stores them, each half as large as the one before it.
pub struct Levels {
    /// The size of the first.
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec<u8>>,
}

pub fn read(package: &Package) -> Result<Texture> {
    package.find(Texture::read)?.context(NO_LEVELS)
}

/// Decodes the largest installed level of `texture` whose sides are at most `side` pixels.
pub fn decode<S: ReadAt>(texture: &Texture, streams: &mut Streams<'_, S>, side: u32) -> Result<Option<Image>> {
    let format = texture.dxgi().and_then(Format::from_dxgi).context("Folio cannot read this texture’s format")?;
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

/// Returns the installed levels of `texture` whose sides are at most `side` pixels, up to the first that is missing.
pub fn levels<S: ReadAt>(texture: &Texture, streams: &mut Streams<'_, S>, side: u32) -> Result<Levels> {
    let mut held: Option<Levels> = None;
    for level in texture.levels.iter().filter(|level| level.width.max(level.height) <= side) {
        match (streams.pixels(level)?, &mut held) {
            (Some(pixels), Some(held)) => held.pixels.push(pixels.to_vec()),
            (Some(pixels), None) => {
                held = Some(Levels { width: level.width, height: level.height, pixels: vec![pixels.to_vec()] });
            }
            (None, Some(_)) => break,
            (None, None) => {}
        }
    }
    held.context(NO_LEVELS)
}
