// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A texture as pixels, or as the levels that a game stores.

use anyhow::{Context, Result};
use std::borrow::Cow;
use tessitura::{Format, Image};

/// What a person is told of a texture that has none to show.
pub const NO_LEVELS: &str = "This texture holds no picture";
/// The longest side of a level that is decoded to be shrunk.
const SHRUNK: u32 = 2048;
const UNKNOWN: &str = "Folio cannot read this texture’s format";

/// What a texture is, before any of its pixels are read.
#[derive(Debug)]
pub struct Texture {
    /// The engine's name for its format.
    pub format: String,
    /// The number that DXGI has for the pixels that [`Levels`] gives, or `None` if it has none.
    pub dxgi: Option<u32>,
    pub srgb: bool,
    /// The width and height of each level, the largest first. Some may not be installed.
    pub levels: Vec<(u32, u32)>,
    /// The first of the levels that the game holds as soon as it shows the texture. It loads those before it when it needs them.
    pub resident: usize,
    /// Whether [`Levels`] gives the pixels in another form than the game stores, one that DXGI has a number for.
    pub converted: bool,
    /// Whether the first row of its pixels is the lowest one.
    pub lowest_first: bool,
}

/// Reads the pixels of a [`Texture`].
pub trait Levels {
    /// Returns the pixels of a level by its place in [`Texture::levels`], or `None` if it is not installed.
    fn pixels(&mut self, level: usize) -> Result<Option<Cow<'_, [u8]>>>;
}

/// Levels of a texture as the game stores them, each half as large as the one before it.
pub struct Stored {
    /// The size of the first.
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec<u8>>,
}

impl Texture {
    /// The number of pixels in its largest level.
    pub fn area(&self) -> usize {
        self.levels.first().map_or(0, |&(width, height)| width as usize * height as usize)
    }

    /// Decodes the largest installed level whose sides are at most `side` pixels. Its first row is the highest one.
    pub fn decode(&self, held: &mut dyn Levels, side: u32) -> Result<Option<Image>> {
        self.dxgi.and_then(Format::from_dxgi).context(UNKNOWN)?;
        for (at, &(width, height)) in self.levels.iter().enumerate() {
            if width.max(height) > side || width.min(height) == 0 {
                continue;
            }
            if let Some(image) = self.decode_level(held, at)? {
                return Ok(Some(image));
            }
        }
        Ok(None)
    }

    /// Decodes one level, or returns `None` if it is not installed. Its first row is the highest one.
    pub fn decode_level(&self, held: &mut dyn Levels, level: usize) -> Result<Option<Image>> {
        let format = self.dxgi.and_then(Format::from_dxgi).context(UNKNOWN)?;
        let Some(&(width, height)) = self.levels.get(level) else { return Ok(None) };
        let Some(pixels) = held.pixels(level)? else { return Ok(None) };
        let mut image = format.decode(&pixels, width, height)?;
        if self.lowest_first {
            turn_over(&mut image);
        }
        Ok(Some(image))
    }

    /// Decodes a level whose sides are at most `side` pixels, or shrinks a larger one if the texture has none.
    pub fn small(&self, held: &mut dyn Levels, side: u32) -> Result<Option<Image>> {
        if let Some(image) = self.decode(held, side)? {
            return Ok(Some(image));
        }
        let mut sides = self.levels.iter().map(|&(width, height)| width.max(height)).filter(|&held| held <= SHRUNK);
        Ok(match sides.next_back() {
            Some(least) => self.decode(held, least)?.map(|image| shrunk(&image, side)),
            None => None,
        })
    }

    /// Returns the installed levels whose sides are at most `side` pixels, up to the first that is missing.
    pub fn stored(&self, held: &mut dyn Levels, side: u32) -> Result<Stored> {
        let mut found: Option<Stored> = None;
        for (at, &(width, height)) in self.levels.iter().enumerate() {
            if width.max(height) > side {
                continue;
            }
            match (held.pixels(at)?, &mut found) {
                (Some(pixels), Some(found)) => found.pixels.push(pixels.into_owned()),
                (Some(pixels), None) => found = Some(Stored { width, height, pixels: vec![pixels.into_owned()] }),
                (None, Some(_)) => break,
                (None, None) => {}
            }
        }
        found.context(NO_LEVELS)
    }

    /// The number of its format for a file that states it so, or why there is none.
    pub fn numbered(&self) -> Result<u32> {
        self.dxgi.context(UNKNOWN)
    }
}

/// Returns a picture with sides of at most `side` pixels, each the mean of a square of the larger one's.
fn shrunk(image: &Image, side: u32) -> Image {
    let step = image.width.max(image.height).div_ceil(side.max(1)).max(1);
    let (width, height) = (image.width.div_ceil(step), image.height.div_ceil(step));
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let (mut sum, mut count) = ([0; 4], 0);
            for row in y * step..((y + 1) * step).min(image.height) {
                let at = |x: u32| (row as usize * image.width as usize + x as usize) * 4;
                let pixels = &image.rgba[at(x * step)..at(((x + 1) * step).min(image.width))];
                for pixel in pixels.chunks_exact(4) {
                    sum.iter_mut().zip(pixel).for_each(|(sum, &v)| *sum += u32::from(v));
                    count += 1;
                }
            }
            rgba.extend(sum.map(|sum| (sum / count) as u8));
        }
    }
    Image { width, height, rgba }
}

/// Puts the last row of a picture first.
pub fn turn_over(image: &mut Image) {
    let row = image.width as usize * 4;
    let half = image.height as usize / 2 * row;
    let from = image.rgba.len() - half;
    let (above, below) = image.rgba.split_at_mut(from);
    for (above, below) in above[..half].chunks_exact_mut(row).zip(below.rchunks_exact_mut(row)) {
        above.swap_with_slice(below);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_shrinks_to_the_mean_of_its_squares_and_keeps_its_edge() {
        let rgba = [0, 10, 20, 30, 40, 50].iter().flat_map(|&v| [v; 4]).collect();
        let small = shrunk(&Image { width: 3, height: 2, rgba }, 2);
        assert_eq!((small.width, small.height, small.rgba), (2, 1, [[20; 4], [35; 4]].concat()));
    }

    #[test]
    fn a_picture_is_turned_over_by_its_rows() {
        for (height, wanted) in [(2, vec![2, 1]), (3, vec![3, 2, 1])] {
            let rgba = (1..=height).flat_map(|row| [row as u8; 8]).collect();
            let mut image = Image { width: 2, height, rgba };
            turn_over(&mut image);
            assert_eq!(image.rgba.chunks(8).map(|row| row[0]).collect::<Vec<_>>(), wanted);
        }
    }
}
