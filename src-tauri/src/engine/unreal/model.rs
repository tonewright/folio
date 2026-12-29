// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The mesh of a package, at the most detailed level that is installed.

use super::motion::ours;
use crate::assets::model::{Axes, Bone, Front, Influences, Model, Slot, Up, COORDINATES, TOO_FEW};
use crate::fault::Fault;
use anyhow::{bail, Context, Result};
use urtext_unreal::assets::{Buffers, Lod};
use urtext_unreal::{Loaded, ReadAt, SkeletalMesh, StaticMesh, Streams};

/// The levels of detail of a mesh, its material slots and its bones.
type Held = (Vec<Lod>, Vec<urtext_unreal::assets::Slot>, Vec<Bone>);

fn held<S: ReadAt>(loaded: &mut Loaded<'_, S>) -> Result<Held> {
    let Some(mesh) = loaded.package.find(SkeletalMesh::read)? else {
        let mesh = loaded.package.find(StaticMesh::read)?.context(Fault::ModelNotInstalled)?;
        return Ok((mesh.lods, mesh.slots, Vec::new()));
    };
    let bone = |bone: urtext_unreal::assets::Bone| Bone {
        name: bone.name,
        parent: bone.parent.map(usize::from),
        pose: ours(&bone.pose),
    };
    Ok((mesh.lods, mesh.slots, mesh.bones.into_iter().map(bone).collect()))
}

pub fn bones<S: ReadAt>(loaded: &mut Loaded<'_, S>) -> Result<Vec<Bone>> {
    Ok(held(loaded)?.2)
}

/// Reads the mesh of a package.
pub fn read<S: ReadAt>(loaded: &mut Loaded<'_, S>) -> Result<Model> {
    let (lods, slots, bones) = held(loaded)?;
    // Characters are modelled facing +Y, and the engine turns them. All else faces +X.
    let front = if bones.is_empty() { Front::X } else { Front::Y };
    let axes = Axes { up: Up::Z, front, metre: 100., lowest_first: false };
    for lod in &lods {
        if let Some(mut model) = level(lod, &mut loaded.streams, axes, !bones.is_empty())? {
            model.slots = slots.into_iter().map(|slot| Slot { name: slot.name, material: slot.material }).collect();
            model.bones = bones;
            return Ok(model);
        }
    }
    bail!(Fault::ModelNotInstalled)
}

/// Reads a level of detail, or returns `None` if it is not installed or draws nothing.
fn level<S: ReadAt>(lod: &Lod, streams: &mut Streams<S>, axes: Axes, skinned: bool) -> Result<Option<Model>> {
    let Some(buffers) = streams.buffers(lod)? else { return Ok(None) };
    let (count, mut model) = (buffers.vertex_count(), Model::new(axes));
    for vertex in 0..count {
        let [x, y, z, _] = buffers.normal(vertex).unwrap_or_default();
        model.vertex(buffers.position(vertex).context(TOO_FEW).context(Fault::DamagedModel)?, [x, y, z])?;
    }
    let coordinate =
        |vertex, set| buffers.uv(vertex, set).filter(|uv| uv.iter().all(|v| v.is_finite())).unwrap_or_default();
    let sets = buffers.uv_channels().min(COORDINATES as u32);
    model.coordinates = (0..sets).map(|set| (0..count).map(|vertex| coordinate(vertex, set)).collect()).collect();
    for section in &lod.sections {
        model.part(section.slot, 0, buffers.section_indices(section))?;
    }
    if model.parts.is_empty() {
        return Ok(None);
    }
    if skinned {
        model.influences = influences(lod, &buffers);
    }
    Ok(Some(model))
}

fn influences(lod: &Lod, buffers: &Buffers) -> Influences {
    // In a damaged file many sections can share a vertex. The first has it.
    let mut owners = vec![None; buffers.vertex_count() as usize];
    for section in &lod.sections {
        let own = owners.iter_mut().skip(section.base_vertex as usize).take(section.vertices as usize);
        own.for_each(|owner| *owner = owner.or(Some(section)));
    }
    let mut held = Influences::default();
    for (vertex, section) in owners.into_iter().enumerate() {
        let of = section.into_iter().flat_map(|section| buffers.influences(section, vertex as u32));
        held.push(of.map(|held| (held.bone, held.weight)));
    }
    held
}
