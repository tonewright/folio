// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as a model to turn.

use super::Viewer;
use crate::assets::look::{look, Coverage, Look};
use crate::assets::model::Model;
use crate::assets::texture::{self, Levels, NO_LEVELS};
use crate::hands::each;
use crate::library::{File, Library};
use crate::packet::packet;
use anyhow::{Context, Result};
use scena_wire::{Axis, Format, Mesh, Payload, Space, Texture};
use serde::Serialize;
use std::collections::BTreeSet;

/// The longest side of a model's texture, in pixels.
const SIDE: u32 = 2048;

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
    levels: Levels,
}

impl Viewer {
    /// Returns the packet of a [`Header`], of the first level of detail that is installed.
    pub fn model(&self, file: &File) -> Result<Vec<u8>> {
        let library = &self.library;
        let model = library.package(file, |loaded| Model::read(loaded, false))?;
        let looks: Vec<_> = each(&model.parts, |(slot, _)| {
            model.slots.get(*slot as usize)?.material.as_deref().map(|name| look(library, name))
        });
        let mut parts = Vec::new();
        for ((slot, range), look) in model.parts.iter().zip(looks) {
            let Look { texture, coverage } = look.unwrap_or_default();
            let name = model.slots.get(*slot as usize).map(|slot| slot.name.clone()).unwrap_or_default();
            parts.push(Part { first: range.start, count: range.len(), name, texture, coverage });
        }
        let paths: BTreeSet<&str> = parts.iter().filter_map(|part| part.texture.as_deref()).collect();
        let paths: Vec<_> = paths.into_iter().collect();
        let textures = each(&paths, |path| skin(library, path).ok());
        let held: Vec<_> =
            paths.iter().zip(&textures).filter_map(|(path, held)| Some((*path, held.as_ref()?))).collect();
        let payload = payload(&model, &held)?;
        let (vertices, triangles) = (model.positions.len(), model.indices.len() / 3);
        packet(&Header { vertices, triangles, bones: model.bones.len(), parts }, &payload)
    }
}

/// Returns a Scena payload of a mesh and the textures it is drawn with, by path.
fn payload(model: &Model, textures: &[(&str, &Skin)]) -> Result<Vec<u8>> {
    // Characters are modelled facing +Y, and the engine turns them. All else faces +X.
    let facing = if model.bones.is_empty() { Axis::PlusX } else { Axis::PlusY };
    let unreal = Space { up: Axis::PlusZ, facing, left_handed: true, clockwise: true };
    let packed = |v: f32| (v * 127.).round() as i8;
    let normals: Vec<_> = model.normals.iter().map(|&[x, y, z]| [packed(x), packed(y), packed(z), 0]).collect();
    let mut mesh = Mesh::new(unreal, &model.positions, &model.indices);
    mesh.normals = Some(&normals);
    mesh.uvs = model.coordinates.first().map(Vec::as_slice);
    let mut payload = Payload::new();
    payload.mesh("asset", &mesh)?;
    for (path, Skin { format, srgb, levels: Levels { width, height, pixels } }) in textures {
        let data: Vec<_> = pixels.iter().map(Vec::as_slice).collect();
        let levels = pixels.len() as u32;
        payload.texture(
            path,
            &Texture { levels, repeats: true, ..Texture::new(*format, *width, *height, *srgb, &data) },
        )?;
    }
    Ok(payload.finish()?)
}

/// Reads a texture as the GPU keeps it where a browser can do so too, and as RGBA otherwise.
fn skin(library: &Library, path: &str) -> Result<Skin> {
    library.package(&File::seen(path), |loaded| {
        let texture = texture::read(&loaded.package)?;
        let format = match texture.dxgi() {
            Some(71 | 72) => Format::Bc1,
            Some(74 | 75) => Format::Bc2,
            Some(77 | 78) => Format::Bc3,
            Some(98 | 99) => Format::Bc7,
            _ => Format::Rgba8,
        };
        let levels = if format == Format::Rgba8 {
            let image = texture::decode(&texture, &mut loaded.streams, SIDE)?.context(NO_LEVELS)?;
            Levels { width: image.width, height: image.height, pixels: vec![image.rgba] }
        } else {
            texture::levels(&texture, &mut loaded.streams, SIDE)?
        };
        Ok(Skin { format, srgb: texture.srgb, levels })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::open_sample;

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
