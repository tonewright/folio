// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as the vertices and triangles of its most detailed level that is installed.

use anyhow::{bail, ensure, Context, Result};
use std::ops::Range;
use urtext_unreal::assets::{Bone, Buffers, Lod, Slot};
use urtext_unreal::{Loaded, ReadAt, SkeletalMesh, StaticMesh, Streams};

const VERTICES: u32 = 3_000_000;
const INDICES: usize = 12_000_000;
/// The most sets of texture coordinates that are read.
const COORDINATES: u32 = 4;

pub struct Model {
    /// The material slots, by which `parts` names its materials.
    pub slots: Vec<Slot>,
    /// The bones, parents before children. Empty for a static mesh.
    pub bones: Vec<Bone>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Each set of texture coordinates, with one for each vertex.
    pub coordinates: Vec<Vec<[f32; 2]>>,
    /// The bones that move each vertex with their weights, heaviest first, if they were asked for.
    pub influences: Vec<Vec<(u16, u16)>>,
    pub indices: Vec<u32>,
    /// The material slot of each section, and its place in `indices`.
    pub parts: Vec<(u16, Range<usize>)>,
}

impl Model {
    /// Reads the mesh of a package. `skinned` asks for the influences of a mesh with bones.
    pub fn read<S: ReadAt>(loaded: &mut Loaded<'_, S>, skinned: bool) -> Result<Self> {
        let (lods, slots, bones) = match loaded.package.find(SkeletalMesh::read)? {
            Some(mesh) => (mesh.lods, mesh.slots, mesh.skeleton),
            None => {
                let mesh = loaded.package.find(StaticMesh::read)?.context("This model’s geometry is not installed.")?;
                (mesh.lods, mesh.slots, Vec::new())
            }
        };
        for lod in &lods {
            if let Some(mut model) = level(lod, &mut loaded.streams, skinned && !bones.is_empty())? {
                (model.slots, model.bones) = (slots, bones);
                return Ok(model);
            }
        }
        bail!("This model’s geometry is not installed.")
    }
}

/// Reads a level of detail, or returns `None` if it is not installed or draws nothing.
fn level<S: ReadAt>(lod: &Lod, streams: &mut Streams<S>, skinned: bool) -> Result<Option<Model>> {
    let Some(buffers) = streams.buffers(lod)? else { return Ok(None) };
    let count = buffers.vertex_count();
    ensure!(count <= VERTICES, "This model is too large.");
    let (mut positions, mut normals) = (Vec::with_capacity(count as usize), Vec::with_capacity(count as usize));
    for vertex in 0..count {
        let position = buffers.position(vertex).context("This model has too few vertices")?;
        ensure!(position.iter().all(|v| v.is_finite()), "This model has a vertex at an invalid position");
        positions.push(position);
        let [x, y, z, _] = buffers.normal(vertex).unwrap_or_default();
        normals.push([x, y, z]);
    }
    let coordinate =
        |vertex, set| buffers.uv(vertex, set).filter(|uv| uv.iter().all(|v| v.is_finite())).unwrap_or_default();
    let sets = buffers.uv_channels().min(COORDINATES);
    let coordinates = (0..sets).map(|set| (0..count).map(|vertex| coordinate(vertex, set)).collect()).collect();
    let (mut indices, mut parts) = (Vec::new(), Vec::new());
    for section in &lod.sections {
        let first = indices.len();
        for index in buffers.section_indices(section) {
            ensure!(index < count && indices.len() < INDICES, "The triangles of this model are damaged or too many");
            indices.push(index);
        }
        if indices.len() > first {
            parts.push((section.slot, first..indices.len()));
        }
    }
    if indices.is_empty() {
        return Ok(None);
    }
    let influences = if skinned { influences(lod, &buffers) } else { Vec::new() };
    let (slots, bones) = Default::default();
    Ok(Some(Model { slots, bones, positions, normals, coordinates, influences, indices, parts }))
}

fn influences(lod: &Lod, buffers: &Buffers) -> Vec<Vec<(u16, u16)>> {
    let mut held = vec![Vec::new(); buffers.vertex_count() as usize];
    for section in &lod.sections {
        let vertices = section.base_vertex..section.base_vertex.saturating_add(section.vertices);
        let of = vertices.clone().zip(held.get_mut(vertices.start as usize..).unwrap_or_default());
        // In a damaged file many sections can share a vertex.
        for (vertex, held) in of.filter(|(_, held)| held.is_empty()) {
            held.extend(buffers.influences(section, vertex).map(|held| (held.bone, held.weight)));
            held.sort_by_key(|&(_, weight)| std::cmp::Reverse(weight));
        }
    }
    held
}
