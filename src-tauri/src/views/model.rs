// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as a model to turn.

use super::Viewer;
use crate::assets::look::{Coverage, Look};
use crate::assets::model::{Axes, Front, Model, Up};
use crate::assets::texture::{turn_over, Stored};
use crate::fault::{Failure, Fault};
use crate::hands::{each, each_with};
use crate::library::{File, Library};
use crate::log::{self, Level};
use crate::packet::packet;
use anyhow::{Context, Result};
use scena_wire::{self as wire, Axis, Format, Mesh, Payload, Space};
use serde::Serialize;
use std::collections::BTreeSet;

/// The longest side of a model's texture, in pixels.
const SIDE: u32 = 2048;
/// How many bones may move a vertex.
const HELD: usize = 8;

/// The header of a model. A Scena payload follows, with one mesh, named `asset`, and the textures of its parts, each under
/// its path.
#[derive(Serialize)]
struct Header {
    vertices: usize,
    triangles: usize,
    bones: usize,
    parts: Vec<Part>,
}

/// The triangles of one material.
#[derive(Serialize)]
struct Part {
    /// The first index and the number of indices.
    first: usize,
    count: usize,
    /// The slot that the mesh names the material by.
    name: String,
    /// The path of its colour texture. The payload lacks one that cannot be read.
    texture: Option<String>,
    coverage: Coverage,
}

/// A texture for the GPU.
struct Skin {
    format: Format,
    srgb: bool,
    levels: Stored,
}

impl Viewer {
    /// Returns the packet of a [`Header`], of the first level of detail that is installed.
    pub fn model(&self, file: &File) -> Result<Vec<u8>> {
        let library = &self.library;
        let model = library.asset(file, |reader, path| reader.model(path))?;
        let looks: Vec<_> = each_with(
            &model.parts,
            || library.game().reader(),
            |reader, (slot, _)| Some(reader.look(model.slots.get(*slot as usize)?.material.as_deref()?)),
        );
        let mut parts = Vec::new();
        for ((slot, range), look) in model.parts.iter().zip(looks) {
            let Look { texture, coverage } = look.unwrap_or_default();
            let name = model.slots.get(*slot as usize).map(|slot| slot.name.clone()).unwrap_or_default();
            parts.push(Part { first: range.start, count: range.len(), name, texture, coverage });
        }
        let paths: BTreeSet<&str> = parts.iter().filter_map(|part| part.texture.as_deref()).collect();
        let paths: Vec<_> = paths.into_iter().collect();
        let textures = each(&paths, |path| {
            let why = |error| log::failed(Level::Warn, "view", "left out a texture", Some(path), &Failure::from(error));
            skin(library, path).map_err(why).ok()
        });
        let held: Vec<_> =
            paths.iter().zip(&textures).filter_map(|(path, held)| Some((*path, held.as_ref()?))).collect();
        let payload = payload(&model, &held)?;
        let (vertices, triangles) = (model.positions.len(), model.indices.len() / 3);
        packet(&Header { vertices, triangles, bones: model.bones.len(), parts }, &payload)
    }
}

fn space(axes: Axes) -> Space {
    let up = if axes.up == Up::Y { Axis::PlusY } else { Axis::PlusZ };
    let facing = match axes.front {
        Front::X => Axis::PlusX,
        Front::Y => Axis::PlusY,
        Front::Z => Axis::PlusZ,
    };
    // Scena takes the order that the numbers have in right-handed axes.
    Space { up, facing, left_handed: true, clockwise: true }
}

/// Returns a Scena payload of a mesh and the textures it is drawn with, by path.
fn payload(model: &Model, textures: &[(&str, &Skin)]) -> Result<Vec<u8>> {
    let packed = |v: f32| (v * 127.).round() as i8;
    let normals: Vec<_> = model.normals.iter().map(|&[x, y, z]| [packed(x), packed(y), packed(z), 0]).collect();
    let (joints, weights) = weighed(model);
    let mut mesh = Mesh::new(space(model.axes), &model.positions, &model.indices);
    mesh.normals = Some(&normals);
    mesh.uvs = model.coordinates.first().map(Vec::as_slice);
    mesh.skin = (!joints.is_empty()).then_some(wire::Skin { joints: &joints, weights: &weights });
    let mut payload = Payload::new();
    payload.mesh("asset", &mesh)?;
    for (path, Skin { format, srgb, levels: Stored { width, height, pixels } }) in textures {
        let data: Vec<_> = pixels.iter().map(Vec::as_slice).collect();
        let levels = pixels.len() as u32;
        payload.texture(
            path,
            &wire::Texture { levels, repeats: true, ..wire::Texture::new(*format, *width, *height, *srgb, &data) },
        )?;
    }
    Ok(payload.finish()?)
}

/// Returns the heaviest bones of each vertex and their weights, which add up to 255.
fn weighed(model: &Model) -> (Vec<[u16; HELD]>, Vec<[u8; HELD]>) {
    let weigh = |held: &[(u16, u16)]| {
        let held = &held[..held.len().min(HELD)];
        let whole = held.iter().map(|&(_, weight)| u32::from(weight)).sum::<u32>().max(1);
        let (mut joints, mut weights, mut left) = ([0; HELD], [0; HELD], u8::MAX);
        for (at, &(bone, weight)) in held.iter().enumerate().skip(1) {
            let share = (u32::from(weight) * 255 / whole) as u8;
            (joints[at], weights[at]) = (bone, share);
            left -= share;
        }
        // The heaviest takes what rounding leaves.
        (joints[0], weights[0]) = (held.first().map_or(0, |&(bone, _)| bone), left);
        (joints, weights)
    };
    model.influences.iter().map(weigh).unzip()
}

/// Reads a texture as the GPU keeps it where a browser can do so too, and as RGBA otherwise.
fn skin(library: &Library, path: &str) -> Result<Skin> {
    let mut made = None;
    library.asset(&File::seen(path), |reader, path| {
        reader.texture(path, &mut |texture, held| {
            let format = match texture.dxgi {
                Some(71 | 72) => Format::Bc1,
                Some(74 | 75) => Format::Bc2,
                Some(77 | 78) => Format::Bc3,
                Some(98 | 99) => Format::Bc7,
                _ => Format::Rgba8,
            };
            let levels = if format == Format::Rgba8 {
                let mut image = texture.decode(held, SIDE)?.context(Fault::TextureNotInstalled)?;
                // The model's coordinates count from the row that is stored first.
                if texture.lowest_first {
                    turn_over(&mut image);
                }
                Stored { width: image.width, height: image.height, pixels: vec![image.rgba] }
            } else {
                texture.stored(held, SIDE)?
            };
            made = Some(Skin { format, srgb: texture.srgb, levels });
            Ok(())
        })
    })?;
    made.context(Fault::TextureNotInstalled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::open_sample;

    #[test]
    fn the_weights_of_a_vertex_fill_a_byte_with_the_heaviest_first() {
        let mut model = Model::new(Axes { up: Up::Y, front: Front::Z, metre: 1., lowest_first: true });
        model.influences.push([(2, 30), (7, 40), (9, 30)].into_iter());
        model.influences.push(std::iter::empty());
        model.influences.push((0..12).map(|bone| (bone, 5)));
        let (joints, weights) = weighed(&model);
        assert_eq!((&joints[0][..3], &weights[0][..4]), (&[7, 2, 9][..], &[103, 76, 76, 0][..]));
        assert_eq!((joints[1], weights[1]), ([0; HELD], [255, 0, 0, 0, 0, 0, 0, 0]));
        assert_eq!(weights[2].iter().map(|&weight| u32::from(weight)).sum::<u32>(), 255);
    }

    #[test]
    fn a_texture_reaches_the_gpu_as_the_game_stores_it() {
        let (viewer, _) = open_sample("skin");
        let Skin { format, srgb, levels } = skin(&viewer.library, "Client/Content/Art/T_Jade.uasset").unwrap();
        assert!(format != Format::Rgba8 && srgb);
        for (level, pixels) in levels.pixels.iter().enumerate() {
            assert_eq!(pixels.len() as u64, format.bytes(levels.width >> level, levels.height >> level));
        }
    }
}
