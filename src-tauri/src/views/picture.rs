// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A texture as pixels, and the small picture that a list shows of a file.

use super::Viewer;
use crate::assets::texture;
use crate::kind::Kind;
use crate::library::{opened, File};
use crate::names::is_package;
use crate::packet::packet;
use anyhow::{Context, Result};
use serde::Serialize;
use tessitura::Image;
use urtext_unreal::Worker;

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
struct Thumbnail {
    kind: Kind,
    width: u32,
    height: u32,
}

impl Viewer {
    /// Returns the packet of a [`Picture`].
    pub fn picture(&self, file: &File) -> Result<Vec<u8>> {
        self.library.package(file, |loaded| {
            let texture = texture::read(&loaded.package)?;
            let full = texture.levels.first().map_or([0, 0], |level| [level.width, level.height]);
            let image = texture::decode(&texture, &mut loaded.streams, PICTURE_SIDE)?;
            let Image { width, height, rgba } =
                image.context("This texture is only installed in sizes over 4096 pixels.")?;
            packet(&Picture { width, height, full, format: texture.format }, &rgba)
        })
    }

    /// Returns the packet of a [`Thumbnail`], which holds only the kind of a file that is no texture.
    pub fn thumbnail(&self, file: &File) -> Result<Vec<u8>> {
        let bare = |kind| packet(&Thumbnail { kind, width: 0, height: 0 }, &[]);
        if !is_package(&file.path) {
            return bare(Kind::of_path(&file.path));
        }
        let source = self.library.source(file)?;
        let mut worker = Worker::default();
        let opened = opened(&source, &file.path, &mut worker)?;
        let kind = Kind::of_package(&opened.header);
        if kind != Kind::Texture {
            return bare(kind);
        }
        let mut loaded = opened.load()?;
        let texture = texture::read(&loaded.package)?;
        match texture::decode(&texture, &mut loaded.streams, THUMBNAIL_SIDE)? {
            Some(Image { width, height, rgba }) => packet(&Thumbnail { kind, width, height }, &rgba),
            None => bare(kind),
        }
    }
}
