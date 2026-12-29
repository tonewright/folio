// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The buffers of the meshes of a model, which the engine hands to the graphics card as they lie in the file.

use super::classes::{GAME_OBJECT, MESH};
use super::hand::{Hand, Object};
use super::scene::skeleton;
use crate::assets::buffers::{Buffers, Holds};
use crate::fault::Fault;
use anyhow::{ensure, Context, Result};
use std::collections::HashSet;
use urtext_unity::assets::Attribute;
use urtext_unity::{Mesh, Value};

/// The most bytes that the meshes of one model may have.
const BYTES: usize = 512 << 20;

impl Hand<'_> {
    /// Returns the buffers of a mesh, or of each that an object of a scene draws.
    pub fn streams(&mut self, path: &str) -> Result<Vec<Buffers>> {
        let object = self.object(path)?;
        if object.class != GAME_OBJECT {
            ensure!(object.class == MESH, Fault::NotAModel);
            return Ok(self.of(&object)?.into_iter().collect());
        }
        let nodes = self.nodes(&object)?;
        let (mut met, mut found, mut bytes) = (HashSet::new(), Vec::new(), 0);
        let drawn = self.draws(&object.file, &nodes)?;
        let bones: Vec<_> = nodes.into_iter().map(|node| node.bone).collect();
        let skeleton = skeleton(&bones).context(Fault::DamagedModel)?;
        for mut drawn in drawn {
            let Some(mesh) = self.shape(&object.file, &skeleton, &mut drawn) else { continue };
            if met.insert((mesh.file.id(), mesh.id)) {
                let Some(held) = self.of(&mesh)? else { continue };
                bytes += held.all.iter().map(|(_, held)| held.len()).sum::<usize>();
                ensure!(bytes <= BYTES, Fault::LargeModel);
                found.push(held);
            }
        }
        Ok(found)
    }

    fn of(&mut self, object: &Object) -> Result<Option<Buffers>> {
        let fields = object.loaded.fields()?;
        let Some(mesh) = Mesh::read(&fields)? else { return Ok(None) };
        let mut held = Vec::new();
        let bytes = self.fetched(&object.file, &mesh.data, &mut held)?;
        let mut all = Vec::new();
        if let Some(Value::Bytes(indices)) = fields.get("m_IndexBuffer") {
            all.push((Holds::Index, indices.to_vec()));
        }
        let vertices = mesh.vertices(bytes)?;
        all.extend(vertices.streams().map(|stream| (holds(stream.attributes[0]), stream.bytes.to_vec())));
        let moved = !(mesh.bind_poses.is_empty() && mesh.bone_hashes.is_empty() && mesh.shapes.is_empty());
        Ok(Some(Buffers { name: mesh.name.into(), moved, all }))
    }
}

/// Names a buffer by the first kind of number in it, as places come before all others.
fn holds(first: Attribute) -> Holds {
    match first {
        Attribute::Position => Holds::Position,
        Attribute::Weights | Attribute::Bones => Holds::Blend,
        _ => Holds::Texcoord,
    }
}
