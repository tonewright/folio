// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The pixels of a texture.

use super::hand::{Hand, Object};
use crate::assets::texture::{Levels, Texture};
use crate::engine::ReadTexture;
use crate::fault::Fault;
use anyhow::{Context, Result};
use std::borrow::Cow;
use urtext_unity::assets::PixelFormat;

/// Rows of a texture that a file of DXGI's formats can hold: the number of its format in linear light and in sRGB, and
/// what turns its pixels into those, if they are not.
struct Form {
    linear: u32,
    srgb: u32,
    turned: Option<Turn>,
}

type Turn = fn(&[u8]) -> Vec<u8>;

fn form(format: PixelFormat) -> Option<Form> {
    use PixelFormat::*;
    let plain = |linear, srgb| Some(Form { linear, srgb, turned: None });
    let turned = |turned| Some(Form { linear: 28, srgb: 29, turned: Some(turned) });
    match format {
        // As a grey picture, as a person expects of one channel.
        A8 | R8 => turned(|bytes| each::<1>(bytes, |[v]| [v, v, v, 255])),
        Rg8 => plain(49, 49),
        Rg16 => plain(35, 35),
        Rgba8 => plain(28, 29),
        Bgra8 => plain(87, 91),
        Rgba16 => plain(11, 11),
        Rgba16Float => plain(10, 10),
        Bc1 => plain(71, 72),
        Bc3 => plain(77, 78),
        Bc4 => plain(80, 80),
        Bc5 => plain(83, 83),
        Bc6h => plain(95, 95),
        Bc7 => plain(98, 99),
        Rgb8 => turned(|bytes| each::<3>(bytes, |[r, g, b]| [r, g, b, 255])),
        Argb8 => turned(|bytes| each::<4>(bytes, |[a, r, g, b]| [r, g, b, a])),
        Rgb16 => turned(|bytes| each::<6>(bytes, |[_, r, _, g, _, b]| [r, g, b, 255])),
        R16 => turned(|bytes| each::<2>(bytes, |[_, r]| [r, r, r, 255])),
        Bgra4 => turned(|bytes| words(bytes, |word| [8, 4, 0, 12].map(|at| four(word >> at)))),
        Abgr4 => turned(|bytes| words(bytes, |word| [12, 8, 4, 0].map(|at| four(word >> at)))),
        B5g6r5 => turned(|bytes| {
            words(bytes, |word| {
                let (r, g, b) = (word >> 11 & 31, word >> 5 & 63, word & 31);
                [(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8, 255]
            })
        }),
        _ => None,
    }
}

fn each<const N: usize>(bytes: &[u8], turn: impl Fn([u8; N]) -> [u8; 4]) -> Vec<u8> {
    bytes.as_chunks::<N>().0.iter().flat_map(|&pixel| turn(pixel)).collect()
}

fn words(bytes: &[u8], turn: impl Fn(u32) -> [u8; 4]) -> Vec<u8> {
    each::<2>(bytes, |pair| turn(u16::from_le_bytes(pair).into()))
}

/// Returns the lowest four bits as a byte.
fn four(word: u32) -> u8 {
    (word & 15) as u8 * 17
}

/// Reads the levels of a texture. The larger ones are not read if none asks for them.
struct Pixels<'a, 'g> {
    hand: &'a mut Hand<'g>,
    object: &'a Object,
    texture: &'a urtext_unity::Texture<'a>,
    turned: Option<Turn>,
    /// The bytes that hold the levels from one on, once they are read.
    held: Option<(u32, Vec<u8>)>,
    level: Vec<u8>,
}

impl Levels for Pixels<'_, '_> {
    fn pixels(&mut self, level: usize) -> Result<Option<Cow<'_, [u8]>>> {
        let level = level as u32;
        // Levels that are packed together are read together.
        let first = if self.texture.is_packed() { 0 } else { level };
        let from = match &self.held {
            Some((from, _)) if *from <= level => *from,
            _ => first,
        };
        let texture = self.texture.clone().without_largest(from)?;
        if self.held.as_ref().is_none_or(|(held, _)| *held != from) {
            let mut bytes = Vec::new();
            let read = self.hand.fetched(&self.object.file, &texture.data, &mut bytes)?;
            let read = if let urtext_unity::assets::Data::Held(_) = &texture.data { read.to_vec() } else { bytes };
            self.held = Some((from, read));
        }
        let Some((_, bytes)) = &self.held else { return Ok(None) };
        let pixels = texture.pixels(bytes)?;
        let Some(held) = pixels.level(level - from, &mut self.level)? else { return Ok(None) };
        let bytes = match self.turned {
            Some(turned) => Cow::Owned(turned(held.bytes)),
            None => Cow::Owned(held.bytes.to_vec()),
        };
        Ok(Some(bytes))
    }
}

impl Hand<'_> {
    pub fn pixels(&mut self, path: &str, read: ReadTexture<'_>) -> Result<()> {
        let object = self.object(path)?;
        let fields = object.loaded.fields()?;
        let held = urtext_unity::Texture::read(&fields)?.context(Fault::NotATexture)?;
        let form = form(held.format);
        let texture = Texture {
            format: format!("{:?}", held.format),
            dxgi: form.as_ref().map(|form| if held.srgb { form.srgb } else { form.linear }),
            srgb: held.srgb,
            levels: (0..held.level_count).map_while(|level| held.level_size(level)).collect(),
            resident: 0,
            converted: form.as_ref().is_some_and(|form| form.turned.is_some()),
            lowest_first: true,
        };
        let turned = form.and_then(|form| form.turned);
        let (hand, held) = (&mut *self, &held);
        read(&texture, &mut Pixels { hand, object: &object, texture: held, turned, held: None, level: Vec::new() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_without_a_number_of_its_own_becomes_rgba() {
        let turned = |format, bytes: &[u8]| form(format).unwrap().turned.unwrap()(bytes);
        assert_eq!(turned(PixelFormat::Rgb8, &[1, 2, 3]), [1, 2, 3, 255]);
        assert_eq!(turned(PixelFormat::Argb8, &[9, 1, 2, 3]), [1, 2, 3, 9]);
        // Red is in the bits from 8 to 11 of the one and from 12 to 15 of the other.
        assert_eq!(turned(PixelFormat::Bgra4, &0xf120_u16.to_le_bytes()), [17, 34, 0, 255]);
        assert_eq!(turned(PixelFormat::Abgr4, &0x120f_u16.to_le_bytes()), [17, 34, 0, 255]);
        assert_eq!(turned(PixelFormat::B5g6r5, &0xf81f_u16.to_le_bytes()), [255, 0, 255, 255]);
    }
}
