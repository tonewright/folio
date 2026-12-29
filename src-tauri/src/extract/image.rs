// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A texture as a picture file.

use super::budget::{Budget, Lent};
use super::Picture;
use crate::assets::texture::Stored;
use crate::engine::Reader;
use crate::fault::Fault;
use anyhow::{Context, Result};
use png::{BitDepth, ColorType, Compression, Encoder};
use tessitura::{write_dds, Image};

/// Returns the bytes of the texture at `path` as a file of `format`, with the memory that making them was lent.
pub fn made<'m>(
    reader: &mut dyn Reader,
    path: &str,
    format: Picture,
    memory: &'m Budget,
) -> Result<(Vec<u8>, Lent<'m>)> {
    let mut made = None;
    reader.texture(path, &mut |texture, held| {
        made = Some(match format {
            Picture::Png => {
                // Four bytes a pixel, and as much again at worst for the file.
                let lent = memory.lend(texture.area().saturating_mul(8));
                (encoded(texture.decode(held, u32::MAX)?.context(Fault::TextureNotInstalled)?)?, lent)
            }
            Picture::Dds => {
                let lent = memory.lend(texture.area().saturating_mul(3));
                let number = texture.numbered()?;
                let Stored { width, height, pixels } = texture.stored(held, u32::MAX)?;
                (write_dds(number, width, height, &pixels.iter().map(Vec::as_slice).collect::<Vec<_>>())?, lent)
            }
        });
        Ok(())
    })?;
    made.context(Fault::TextureNotInstalled)
}

fn encoded(mut image: Image) -> Result<Vec<u8>> {
    let opaque = image.rgba.chunks_exact(4).all(|pixel| pixel[3] == u8::MAX);
    if opaque {
        let pixels = image.rgba.len() / 4;
        for at in 0..pixels {
            image.rgba.copy_within(4 * at..4 * at + 3, 3 * at);
        }
        image.rgba.truncate(3 * pixels);
    }
    let mut file = Vec::with_capacity(image.rgba.len() / 4);
    let mut encoder = Encoder::new(&mut file, image.width, image.height);
    encoder.set_color(if opaque { ColorType::Rgb } else { ColorType::Rgba });
    encoder.set_depth(BitDepth::Eight);
    // The default takes nine times as long for a file a tenth smaller.
    encoder.set_compression(Compression::Fast);
    encoder.write_header()?.write_image_data(&image.rgba)?;
    Ok(file)
}
