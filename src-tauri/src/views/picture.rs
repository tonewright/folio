// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A texture as pixels, and the small picture that a list shows of a file.

use super::Viewer;
use crate::assets::texture::NO_LEVELS;
use crate::kind::Kind;
use crate::library::File;
use crate::packet::packet;
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use tessitura::{ColourSpace, Format, Image};

/// The longest side of a picture, in pixels.
const PICTURE_SIDE: u32 = 4096;
/// The longest side of a thumbnail, in pixels.
const THUMBNAIL_SIDE: u32 = 256;
const NO_LEVEL: &str = "This texture has no such level.";

/// The header of a picture. Its pixels follow as RGBA, a byte each.
#[derive(Serialize)]
struct Picture {
    width: u32,
    height: u32,
    /// The size of the whole texture, of which the picture may be a smaller level.
    full: [u32; 2],
    format: String,
}

/// The header of one level of a texture. Its bytes follow as the game stores them, or none if it is not installed.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Level {
    width: u32,
    height: u32,
    /// How many levels the texture has, installed or not.
    count: usize,
    resident: usize,
    /// The number that DXGI has for the format, with its colour space.
    dxgi: Option<u32>,
    srgb: bool,
    converted: bool,
    /// Whether the pixels that it decodes to are those that a graphics card reads.
    exact: bool,
    bottom_up: bool,
}

/// The header of a thumbnail. The pixels of a texture follow.
#[derive(Serialize)]
struct Thumbnail {
    kind: Kind,
    width: u32,
    height: u32,
}

impl Viewer {
    /// Returns the packet of a [`Picture`] of one level, or of the largest whose sides are not too long.
    pub fn picture(&self, file: &File, level: Option<usize>) -> Result<Vec<u8>> {
        let mut made = Vec::new();
        self.library.asset(file, |reader, path| {
            reader.texture(path, &mut |texture, held| {
                ensure!(texture.area() > 0, NO_LEVELS);
                let full = texture.levels.first().map_or([0, 0], |&(width, height)| [width, height]);
                let Image { width, height, rgba } = match level {
                    Some(level) => texture.decode_level(held, level)?.context(NO_LEVEL)?,
                    None => {
                        let image = texture.decode(held, PICTURE_SIDE)?;
                        image.context("This texture is only installed in sizes over 4096 pixels.")?
                    }
                };
                made = packet(&Picture { width, height, full, format: texture.format.clone() }, &rgba)?;
                Ok(())
            })
        })?;
        Ok(made)
    }

    /// Returns the packet of a [`Level`].
    pub fn level(&self, file: &File, level: usize) -> Result<Vec<u8>> {
        let mut made = Vec::new();
        self.library.asset(file, |reader, path| {
            reader.texture(path, &mut |texture, held| {
                let &(width, height) = texture.levels.get(level).context(NO_LEVEL)?;
                let dxgi = texture.dxgi.map(|dxgi| tessitura::in_space(dxgi, ColourSpace::of(texture.srgb)));
                let header = Level {
                    width,
                    height,
                    count: texture.levels.len(),
                    resident: texture.resident,
                    dxgi,
                    srgb: dxgi.is_some_and(Format::is_srgb),
                    converted: texture.converted,
                    exact: dxgi.is_some_and(Format::decodes_exactly),
                    bottom_up: texture.lowest_first,
                };
                made = packet(&header, &held.pixels(level)?.unwrap_or_default())?;
                Ok(())
            })
        })?;
        Ok(made)
    }

    /// Returns the packet of a [`Thumbnail`], which holds only the kind of a file that is no texture.
    pub fn thumbnail(&self, file: &File) -> Result<Vec<u8>> {
        let bare = |kind| packet(&Thumbnail { kind, width: 0, height: 0 }, &[]);
        let named = self.library.naming().kind(&file.path);
        if let Some(kind) = named.filter(|&kind| kind != Kind::Texture) {
            return bare(kind);
        }
        self.library.asset(file, |reader, path| {
            let kind = named.map_or_else(|| reader.kind(path), Ok)?;
            if kind != Kind::Texture {
                return bare(kind);
            }
            let mut made = None;
            reader.texture(path, &mut |texture, held| {
                made = texture.small(held, THUMBNAIL_SIDE)?;
                Ok(())
            })?;
            match made {
                Some(Image { width, height, rgba }) => packet(&Thumbnail { kind, width, height }, &rgba),
                None => bare(kind),
            }
        })
    }
}
