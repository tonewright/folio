// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The buffers of the meshes of a model, which the engine hands to the graphics card as they lie in the file.

use super::classes::{GAME_OBJECT, MESH};
use super::hand::{Hand, Object};
use crate::assets::buffers::{Buffers, Holds};
use anyhow::{ensure, Context, Result};
use std::collections::HashSet;
use urtext_unity::assets::{Attribute, Vertices};
use urtext_unity::{Mesh, Struct, Value};

/// The most bytes that the meshes of one model may have.
const BYTES: usize = 512 << 20;
/// What each vertex buffer begins at a multiple of.
const ALIGNED: usize = 16;
const DAMAGED: &str = "This model has damaged vertices.";

/// Every kind of number that a vertex can have, in the order in which a mesh lists its channels.
fn attributes() -> impl Iterator<Item = Attribute> {
    let first = [Attribute::Position, Attribute::Normal, Attribute::Tangent, Attribute::Colour];
    first.into_iter().chain((0..8).map(Attribute::Uv)).chain([Attribute::Weights, Attribute::Bones])
}

impl Hand<'_> {
    /// Returns the buffers of a mesh, or of each that an object of a scene draws.
    pub fn streams(&mut self, path: &str) -> Result<Vec<Buffers>> {
        let object = self.object(path)?;
        if object.class != GAME_OBJECT {
            ensure!(object.class == MESH, "This file is not a model.");
            return Ok(self.of(&object)?.into_iter().collect());
        }
        let nodes = self.nodes(&object)?;
        let (mut met, mut found, mut bytes) = (HashSet::new(), Vec::new(), 0);
        for mesh in self.draws(&object.file, &nodes)?.into_iter().filter_map(|drawn| drawn.mesh) {
            // A mesh of the engine itself lies in no file of the game.
            let Ok(mesh) = self.followed(&object.file, mesh) else { continue };
            if met.insert((mesh.file.id(), mesh.id)) {
                let Some(held) = self.of(&mesh)? else { continue };
                bytes += held.all.iter().map(|(_, held)| held.len()).sum::<usize>();
                ensure!(bytes <= BYTES, "This model is too large.");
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
        all.extend(split(&fields, &mesh.vertices(bytes)?, bytes)?);
        let moved = !(mesh.bind_poses.is_empty() && mesh.bone_hashes.is_empty() && mesh.shapes.is_empty());
        Ok(Some(Buffers { name: mesh.name.into(), moved, all }))
    }
}

/// Cuts the bytes of a mesh's vertices into its buffers, which lie one after the other.
fn split(mesh: &Struct, vertices: &Vertices, bytes: &[u8]) -> Result<Vec<(Holds, Vec<u8>)>> {
    let Some(Value::Struct(data)) = mesh.get("m_VertexData") else { return Ok(Vec::new()) };
    let Some(Value::Array(channels)) = data.get("m_Channels") else { return Ok(Vec::new()) };
    let mut streams: Vec<(usize, Holds, usize)> = Vec::new();
    for (attribute, laid) in attributes().zip(channels.iter()) {
        let (Some(channel), Value::Struct(laid)) = (vertices.channel(attribute), laid) else { continue };
        let number = |name| match laid.get(name) {
            Some(Value::Unsigned(n)) => usize::try_from(n).context(DAMAGED),
            Some(Value::Int(n)) => usize::try_from(n).context(DAMAGED),
            _ => anyhow::bail!(DAMAGED),
        };
        let end = number("offset")? + channel.format().size() * usize::from(channel.components());
        let holds = match attribute {
            Attribute::Position => Holds::Position,
            Attribute::Weights | Attribute::Bones => Holds::Blend,
            _ => Holds::Texcoord,
        };
        let stream = number("stream")?;
        match streams.iter_mut().find(|(held, ..)| *held == stream) {
            // The first kind of number names a buffer, as places come before all others.
            Some((_, _, stride)) => *stride = end.max(*stride),
            None => streams.push((stream, holds, end)),
        }
    }
    streams.sort_by_key(|&(stream, ..)| stream);
    let mut from = 0usize;
    let mut cut = |(_, holds, stride): (usize, Holds, usize)| {
        let at = from.next_multiple_of(ALIGNED);
        from = at + stride.next_multiple_of(4) * vertices.count() as usize;
        Ok((holds, bytes.get(at..from).context(DAMAGED)?.to_vec()))
    };
    streams.into_iter().map(&mut cut).collect()
}
