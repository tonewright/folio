// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as a model to turn.

use super::look::{Coverage, Look, Pixels};
use crate::hands::each;
use crate::library::{File, Library};
use crate::packet::packet;
use anyhow::{bail, ensure, Context, Result};
use scena_wire::{Axis, Mesh, Payload, Space, Texture};
use serde::Serialize;
use std::collections::BTreeSet;
use std::ops::Range;
use urtext_unreal::assets::{Lod, Slot};
use urtext_unreal::{ReadAt, SkeletalMesh, StaticMesh, Streams, Worker};

const MESH_VERTICES: u32 = 3_000_000;
const MESH_INDICES: usize = 12_000_000;

/// The header of a model. A Scena payload follows, with one mesh, named `asset`, and the textures of its parts, each under
/// its path.
#[derive(Serialize)]
struct Model {
    vertices: u32,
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

impl Library {
    /// Returns the packet of a [`Model`], of the first level of detail that is installed.
    pub fn model(&self, file: &File) -> Result<Vec<u8>> {
        let source = self.source(file)?;
        let mut worker = Worker::default();
        let mut loaded = source.package(&file.path, &mut worker)?.context("This file is not mounted.")?.load()?;
        if let Some(mesh) = loaded.package.find(SkeletalMesh::read)? {
            return self.packed(&mesh.lods, &mesh.slots, mesh.skeleton.len(), &mut loaded.streams);
        }
        let mesh = loaded.package.find(StaticMesh::read)?.context("No installed geometry for this mesh.")?;
        self.packed(&mesh.lods, &mesh.slots, 0, &mut loaded.streams)
    }

    fn packed<S: ReadAt>(
        &self,
        lods: &[Lod],
        slots: &[Slot],
        bones: usize,
        streams: &mut Streams<S>,
    ) -> Result<Vec<u8>> {
        for lod in lods {
            let Some(geometry) = geometry(lod, streams)? else { continue };
            let looks: Vec<_> = each(&geometry.parts, |(slot, _)| {
                slots.get(*slot as usize)?.material.as_deref().map(|name| self.look(name))
            });
            let mut parts = Vec::new();
            for ((slot, range), look) in geometry.parts.iter().zip(looks) {
                let Look { texture, coverage } = look.unwrap_or_default();
                let name = slots.get(*slot as usize).map(|slot| slot.name.clone()).unwrap_or_default();
                parts.push(Part { first: range.start, count: range.len(), name, texture, coverage });
            }
            let paths: BTreeSet<&str> = parts.iter().filter_map(|part| part.texture.as_deref()).collect();
            let paths: Vec<_> = paths.into_iter().collect();
            let textures = each(&paths, |path| self.pixels(path).ok());
            let held: Vec<_> =
                paths.iter().zip(&textures).filter_map(|(path, held)| Some((*path, held.as_ref()?))).collect();
            // Characters are modelled facing +Y, and the engine turns them. All else faces +X.
            let facing = if bones > 0 { Axis::PlusY } else { Axis::PlusX };
            let payload = payload(&geometry, facing, &held)?;
            let (vertices, triangles) = (geometry.positions.len() as u32, geometry.indices.len() / 3);
            return packet(&Model { vertices, triangles, bones, parts }, &payload);
        }
        bail!("No installed geometry for this mesh.")
    }
}

struct Geometry {
    positions: Vec<[f32; 3]>,
    normals: Vec<[i8; 4]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
    /// The material slot of each section, and its place in `indices`.
    parts: Vec<(u16, Range<usize>)>,
}

/// Reads a level of detail, or returns `None` if it is not installed or draws nothing.
fn geometry<S: ReadAt>(lod: &Lod, streams: &mut Streams<S>) -> Result<Option<Geometry>> {
    let Some(buffers) = streams.buffers(lod)? else { return Ok(None) };
    let vertices = buffers.vertex_count();
    ensure!(vertices <= MESH_VERTICES, "This mesh is too large to preview.");
    let room = vertices as usize;
    let (mut positions, mut normals, mut uvs) =
        (Vec::with_capacity(room), Vec::with_capacity(room), Vec::with_capacity(room));
    for vertex in 0..vertices {
        let position = buffers.position(vertex).context("Incomplete vertices")?;
        ensure!(position.iter().all(|v| v.is_finite()), "Invalid position");
        positions.push(position);
        normals.push(buffers.normal(vertex).unwrap_or_default().map(|v| (v * 127.).round() as i8));
        uvs.push(buffers.uv(vertex, 0).filter(|uv| uv.iter().all(|v| v.is_finite())).unwrap_or_default());
    }
    let (mut indices, mut parts) = (Vec::new(), Vec::new());
    for section in &lod.sections {
        let first = indices.len();
        for index in buffers.section_indices(section) {
            ensure!(index < vertices && indices.len() < MESH_INDICES, "Invalid or oversized index buffer");
            indices.push(index);
        }
        if indices.len() > first {
            parts.push((section.slot, first..indices.len()));
        }
    }
    Ok((!indices.is_empty()).then_some(Geometry { positions, normals, uvs, indices, parts }))
}

/// Returns a Scena payload of a mesh and the textures it is drawn with, by path.
fn payload(geometry: &Geometry, facing: Axis, textures: &[(&str, &Pixels)]) -> Result<Vec<u8>> {
    let unreal = Space { up: Axis::PlusZ, facing, left_handed: true, clockwise: true };
    let mut mesh = Mesh::new(unreal, &geometry.positions, &geometry.indices);
    mesh.normals = Some(&geometry.normals);
    mesh.uvs = Some(&geometry.uvs);
    let mut payload = Payload::new();
    payload.mesh("asset", &mesh)?;
    for (path, Pixels { format, width, height, levels, srgb, bytes }) in textures {
        let data: &[&[u8]] = &[bytes];
        let texture = Texture { levels: *levels, repeats: true, ..Texture::new(*format, *width, *height, *srgb, data) };
        payload.texture(path, &texture)?;
    }
    Ok(payload.finish()?)
}
