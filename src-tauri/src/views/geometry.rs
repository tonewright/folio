// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The numbers of a mesh, for a plugin. The viewer draws the packet of `model` instead.

use super::Viewer;
use crate::assets::buffers::Holds;
use crate::assets::model::{Model, Up};
use crate::library::File;
use crate::packet::packet;
use anyhow::Result;
use serde::Serialize;

/// The header of a mesh. Its numbers follow, four bytes each: three floats for the place of each vertex, three for its
/// normal, two for each of its sets of texture coordinates from the top of the picture, and then the corners of the triangles as integers.
#[derive(Serialize)]
struct Geometry {
    vertices: usize,
    coordinates: usize,
    corners: usize,
    parts: Vec<Part>,
    bones: Vec<String>,
    up: &'static str,
    /// How many units make a metre.
    metre: f32,
}

/// The triangles of one material.
#[derive(Serialize)]
struct Part {
    name: String,
    first: usize,
    count: usize,
}

/// The header of the buffers of one mesh. Their bytes follow, all of one mesh before those of the next.
#[derive(Serialize)]
struct Stored {
    name: String,
    moved: bool,
    buffers: Vec<Held>,
}

#[derive(Serialize)]
struct Held {
    holds: Holds,
    size: usize,
}

impl Viewer {
    /// Returns the packet of the [`Stored`] of each mesh.
    pub fn buffers(&self, file: &File) -> Result<Vec<u8>> {
        let meshes = self.library.asset(file, |reader, path| reader.buffers(path))?;
        let mut bytes = Vec::new();
        let mut stored = Vec::with_capacity(meshes.len());
        for mesh in meshes {
            let mut buffers = Vec::with_capacity(mesh.all.len());
            for (holds, held) in mesh.all {
                buffers.push(Held { holds, size: held.len() });
                bytes.extend(held);
            }
            stored.push(Stored { name: mesh.name, moved: mesh.moved, buffers });
        }
        packet(&serde_json::json!({ "meshes": stored }), &bytes)
    }

    /// Returns the packet of a [`Geometry`].
    pub fn geometry(&self, file: &File) -> Result<Vec<u8>> {
        written(self.library.asset(file, |reader, path| reader.model(path))?)
    }
}

fn written(model: Model) -> Result<Vec<u8>> {
    let part = |(slot, corners): &(u16, std::ops::Range<usize>)| Part {
        name: model.slots.get(usize::from(*slot)).map(|slot| slot.name.clone()).unwrap_or_default(),
        first: corners.start,
        count: corners.len(),
    };
    let header = Geometry {
        vertices: model.positions.len(),
        coordinates: model.coordinates.len(),
        corners: model.indices.len(),
        parts: model.parts.iter().map(part).collect(),
        bones: model.bones.iter().map(|bone| bone.name.clone()).collect(),
        up: if model.axes.up == Up::Y { "y" } else { "z" },
        metre: model.axes.metre,
    };
    // A texture's picture starts at the top, so its places are counted from there.
    let turned = |[u, v]: [f32; 2]| if model.axes.lowest_first { [u, 1. - v] } else { [u, v] };
    let coordinates = model.coordinates.iter().flatten().flat_map(|&place| turned(place));
    let places = model.positions.iter().chain(&model.normals).flatten();
    let floats = places.copied().chain(coordinates).map(f32::to_le_bytes);
    let bytes: Vec<u8> = floats.chain(model.indices.iter().map(|v| v.to_le_bytes())).flatten().collect();
    packet(&header, &bytes)
}
