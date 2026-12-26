// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as a model to turn.

use crate::library::{File, Library};
use crate::packet::packet;
use anyhow::{bail, ensure, Context, Result};
use scena_wire::{Axis, Mesh, Payload, Space};
use serde::Serialize;
use urtext_unreal::assets::Lod;
use urtext_unreal::{ReadAt, SkeletalMesh, StaticMesh, Streams, Worker};

const MESH_VERTICES: u32 = 3_000_000;
const MESH_INDICES: usize = 12_000_000;

/// The header of a model. A Scena payload with one mesh, named `asset`, follows.
#[derive(Serialize)]
struct Model {
    vertices: u32,
    triangles: usize,
    bones: usize,
}

impl Library {
    /// Returns the packet of a [`Model`], of the first level of detail that is installed.
    pub fn model(&self, file: &File) -> Result<Vec<u8>> {
        let source = self.source(file)?;
        let mut worker = Worker::default();
        let mut loaded = source.package(&file.path, &mut worker)?.context("This file is not mounted.")?.load()?;
        if let Some(mesh) = loaded.package.find(SkeletalMesh::read)? {
            return packed(&mesh.lods, mesh.skeleton.len(), &mut loaded.streams);
        }
        let mesh = loaded.package.find(StaticMesh::read)?.context("No installed geometry for this mesh.")?;
        packed(&mesh.lods, 0, &mut loaded.streams)
    }
}

fn packed<S: ReadAt>(lods: &[Lod], bones: usize, streams: &mut Streams<'_, S>) -> Result<Vec<u8>> {
    for lod in lods {
        if let Some(Geometry { vertices, triangles, payload }) = geometry(lod, streams)? {
            return packet(&Model { vertices, triangles, bones }, &payload);
        }
    }
    bail!("No installed geometry for this mesh.")
}

struct Geometry {
    vertices: u32,
    triangles: usize,
    /// A Scena payload with one mesh, named `asset`.
    payload: Vec<u8>,
}

/// Reads a level of detail, or returns `None` if it is not installed or draws nothing.
fn geometry<S: ReadAt>(lod: &Lod, streams: &mut Streams<'_, S>) -> Result<Option<Geometry>> {
    let Some(buffers) = streams.buffers(lod)? else { return Ok(None) };
    let vertices = buffers.vertex_count();
    ensure!(vertices <= MESH_VERTICES, "This mesh is too large to preview.");
    let mut positions = Vec::with_capacity(vertices as usize);
    let mut normals = Vec::with_capacity(vertices as usize);
    for vertex in 0..vertices {
        let position = buffers.position(vertex).context("Incomplete vertices")?;
        ensure!(position.iter().all(|v| v.is_finite()), "Invalid position");
        positions.push(position);
        normals.push(buffers.normal(vertex).unwrap_or_default().map(|v| (v * 127.).round() as i8));
    }
    let mut indices = Vec::new();
    for section in &lod.sections {
        for index in buffers.section_indices(section) {
            ensure!(index < vertices && indices.len() < MESH_INDICES, "Invalid or oversized index buffer");
            indices.push(index);
        }
    }
    if indices.is_empty() {
        return Ok(None);
    }
    let unreal = Space { up: Axis::PlusZ, facing: Axis::PlusX, left_handed: true, clockwise: true };
    let mut mesh = Mesh::new(unreal, &positions, &indices);
    mesh.normals = Some(&normals);
    let mut payload = Payload::new();
    payload.mesh("asset", &mesh)?;
    Ok(Some(Geometry { vertices, triangles: indices.len() / 3, payload: payload.finish()? }))
}
