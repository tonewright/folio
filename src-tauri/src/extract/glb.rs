// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as a binary glTF file: its triangles by material, its bones and the pictures it shows.

use super::space::{columns, inverses, metres, rotation, turned};
use super::task::Task;
use crate::assets::look::Coverage;
use crate::assets::model::Model;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use urtext_unreal::assets::Bone;

/// The bones of one set of weights. A vertex with more has further sets.
const SET: usize = 4;

const FLOAT: u32 = 5126;
const SHORT: u32 = 5123;
const INT: u32 = 5125;
const VERTICES: u32 = 34962;
const INDICES: u32 = 34963;

/// Returns the file of the mesh at `path`. The pictures of its materials are written beside it, each where its own package
/// lies, and named by the way there.
pub fn written(task: &Task, path: &str, model: &Model) -> Result<Vec<u8>> {
    let mut file = File::default();
    let normals = model.normals.iter().map(|&n| unit(turned(n)));
    let positions: Vec<_> = model.positions.iter().map(|&at| metres(at)).collect();
    let bound = |pick: fn(f32, f32) -> f32| {
        positions.iter().copied().reduce(|a, b| [pick(a[0], b[0]), pick(a[1], b[1]), pick(a[2], b[2])])
    };
    let place = file.floats("VEC3", positions.as_flattened(), Some(VERTICES));
    file.accessors[place]["min"] = json!(bound(f32::min));
    file.accessors[place]["max"] = json!(bound(f32::max));
    let mut attributes = json!({ "POSITION": place });
    let normals: Vec<_> = normals.collect();
    attributes["NORMAL"] = file.floats("VEC3", normals.as_flattened(), Some(VERTICES)).into();
    for (set, held) in model.coordinates.iter().enumerate() {
        attributes[format!("TEXCOORD_{set}")] = file.floats("VEC2", held.as_flattened(), Some(VERTICES)).into();
    }
    let sets = model.influences.iter().map(Vec::len).max().unwrap_or(0).div_ceil(SET);
    let weighed: Vec<_> = model.influences.iter().map(|held| weighed(held)).collect();
    for set in 0..sets {
        let pick = |of: fn(&(u16, u16)) -> u16| -> Vec<u16> {
            let four =
                |held: &Vec<(u16, u16)>| std::array::from_fn::<_, SET, _>(|at| held.get(set * SET + at).map_or(0, of));
            weighed.iter().flat_map(four).collect()
        };
        attributes[format!("JOINTS_{set}")] = file.shorts(&pick(|held| held.0), false).into();
        attributes[format!("WEIGHTS_{set}")] = file.shorts(&pick(|held| held.1), true).into();
    }

    let (mut primitives, mut materials) = (Vec::new(), Materials::default());
    for (slot, range) in &model.parts {
        let corners = &model.indices[range.clone()];
        let bytes: Vec<u8> = corners.iter().flat_map(|index| index.to_le_bytes()).collect();
        let indices = file.accessor(&bytes, corners.len(), "SCALAR", INT, Some(INDICES));
        let material = materials.of(task, path, model, *slot);
        primitives.push(json!({ "attributes": attributes, "indices": indices, "material": material }));
    }

    let name = task.named(path, "glb");
    let name = name.rsplit('/').next().and_then(|name| name.strip_suffix(".glb")).unwrap_or_default();
    let mut nodes: Vec<Value> = model.bones.iter().map(node).collect();
    for (at, bone) in model.bones.iter().enumerate() {
        if let Some(parent) = bone.parent {
            let parent = nodes.get_mut(usize::from(parent)).context("Invalid skeleton")?;
            match parent["children"].as_array_mut() {
                Some(children) => children.push(at.into()),
                None => parent["children"] = json!([at]),
            }
        }
    }
    let mut shown: Vec<usize> = (0..nodes.len()).filter(|&at| model.bones[at].parent.is_none()).collect();
    shown.push(nodes.len());
    nodes.push(json!({ "name": name, "mesh": 0 }));
    let mut document = json!({
        "asset": { "version": "2.0", "generator": "Folio" },
        "scene": 0,
        "scenes": [{ "nodes": shown }],
        "meshes": [{ "name": name, "primitives": primitives }],
        "materials": materials.held,
    });
    if !model.bones.is_empty() {
        let inverse: Vec<f32> = inverses(&model.bones)?.iter().flat_map(columns).collect();
        let joints: Vec<_> = (0..model.bones.len()).collect();
        document["skins"] = json!([{ "joints": joints, "inverseBindMatrices": file.floats("MAT4", &inverse, None) }]);
        nodes[model.bones.len()]["skin"] = json!(0);
    }
    if !materials.images.is_empty() {
        let textures: Vec<_> = (0..materials.images.len()).map(|at| json!({ "source": at, "sampler": 0 })).collect();
        document["images"] = materials.images.into();
        document["textures"] = textures.into();
        // Smooth, with smaller levels from a distance, and repeated past its edges.
        document["samplers"] = json!([{ "magFilter": 9729, "minFilter": 9987 }]);
    }
    document["nodes"] = nodes.into();
    file.finish(document)
}

/// The bytes that a document describes, and what it says of them.
#[derive(Default)]
struct File {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl File {
    fn accessor(&mut self, bytes: &[u8], count: usize, shape: &str, number: u32, target: Option<u32>) -> usize {
        let mut view = json!({ "buffer": 0, "byteOffset": self.bytes.len(), "byteLength": bytes.len() });
        if let Some(target) = target {
            view["target"] = target.into();
        }
        self.views.push(view);
        self.bytes.extend_from_slice(bytes);
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        let view = self.views.len() - 1;
        self.accessors.push(json!({ "bufferView": view, "componentType": number, "count": count, "type": shape }));
        self.accessors.len() - 1
    }

    fn floats(&mut self, shape: &str, held: &[f32], target: Option<u32>) -> usize {
        let numbers = match shape {
            "VEC2" => 2,
            "VEC3" => 3,
            _ => 16,
        };
        let bytes: Vec<u8> = held.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.accessor(&bytes, held.len() / numbers, shape, FLOAT, target)
    }

    /// Adds four numbers for each vertex. `share` says that they stand for 0 to 1.
    fn shorts(&mut self, held: &[u16], share: bool) -> usize {
        let bytes: Vec<u8> = held.iter().flat_map(|v| v.to_le_bytes()).collect();
        let place = self.accessor(&bytes, held.len() / 4, "VEC4", SHORT, Some(VERTICES));
        if share {
            self.accessors[place]["normalized"] = true.into();
        }
        place
    }

    /// Returns the whole file: a header, then the document and the bytes, each after its length and its name.
    fn finish(self, mut document: Value) -> Result<Vec<u8>> {
        document["buffers"] = json!([{ "byteLength": self.bytes.len() }]);
        document["bufferViews"] = self.views.into();
        document["accessors"] = self.accessors.into();
        let mut text = serde_json::to_vec(&document)?;
        text.resize(text.len().next_multiple_of(4), b' ');
        let length = |bytes: usize| u32::try_from(bytes).context("This mesh is too large.");
        let mut out = Vec::with_capacity(28 + text.len() + self.bytes.len());
        out.extend(b"glTF");
        out.extend(2u32.to_le_bytes());
        out.extend(length(28 + text.len() + self.bytes.len())?.to_le_bytes());
        for (name, held) in [(b"JSON", &text), (b"BIN\0", &self.bytes)] {
            out.extend(length(held.len())?.to_le_bytes());
            out.extend(name);
            out.extend(held);
        }
        Ok(out)
    }
}

/// The materials of a mesh, each slot once, and the pictures they show, each once.
#[derive(Default)]
struct Materials {
    slots: BTreeMap<u16, usize>,
    held: Vec<Value>,
    images: Vec<Value>,
    places: BTreeMap<String, Option<usize>>,
}

impl Materials {
    fn of(&mut self, task: &Task, path: &str, model: &Model, slot: u16) -> usize {
        if let Some(&held) = self.slots.get(&slot) {
            return held;
        }
        let slot_of = model.slots.get(usize::from(slot));
        let look = slot_of.and_then(|slot| slot.material.as_deref()).map(|name| task.look(name)).unwrap_or_default();
        let mut surface = json!({ "metallicFactor": 0, "roughnessFactor": 0.8 });
        if let Some(texture) = look.texture.as_deref().and_then(|texture| self.image(task, path, texture)) {
            surface["baseColorTexture"] = json!({ "index": texture });
        }
        let name = slot_of.map_or("", |slot| &slot.name);
        let mode = match look.coverage {
            Coverage::Solid => "OPAQUE",
            Coverage::Cutout => "MASK",
            Coverage::Blend => "BLEND",
        };
        self.held
            .push(json!({ "name": name, "pbrMetallicRoughness": surface, "alphaMode": mode, "doubleSided": true }));
        self.slots.insert(slot, self.held.len() - 1);
        self.held.len() - 1
    }

    fn image(&mut self, task: &Task, path: &str, texture: &str) -> Option<usize> {
        if let Some(&held) = self.places.get(texture) {
            return held;
        }
        let held = task.shown(texture).then(|| {
            let file = task.named(texture, "png");
            self.images.push(json!({ "name": stem(&file), "uri": way(path, &file) }));
            self.images.len() - 1
        });
        self.places.insert(texture.to_owned(), held);
        held
    }
}

fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Returns the way from the file at `from` to the one at `to`, as a relative address.
fn way(from: &str, to: &str) -> String {
    let (from, to): (Vec<_>, Vec<_>) = (from.split('/').collect(), to.split('/').collect());
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count().min(from.len() - 1).min(to.len() - 1);
    let up = std::iter::repeat_n("..".to_owned(), from.len() - 1 - shared);
    up.chain(to[shared..].iter().map(|part| address(part))).collect::<Vec<_>>().join("/")
}

/// Writes one part of an address, with `%` codes for what may not stand in one.
fn address(part: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte);
    let spelled = |byte: u8| if plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") };
    part.bytes().map(spelled).collect()
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = v.iter().map(|v| v * v).sum::<f32>().sqrt();
    // glTF allows no normal of another length, so a missing one points up.
    if length > 1e-6 {
        v.map(|v| v / length)
    } else {
        [0., 1., 0.]
    }
}

/// Returns a vertex's influences with weights that make up a whole, as rounding can leave them short of it.
fn weighed(held: &[(u16, u16)]) -> Vec<(u16, u16)> {
    let sum: u32 = held.iter().map(|&(_, weight)| u32::from(weight)).sum();
    if sum == 0 {
        return vec![(0, u16::MAX)];
    }
    let whole = u32::from(u16::MAX);
    let mut held: Vec<_> =
        held.iter().map(|&(bone, weight)| (bone, (u32::from(weight) * whole / sum) as u16)).collect();
    let short = whole - held.iter().map(|&(_, weight)| u32::from(weight)).sum::<u32>();
    held[0].1 += short as u16;
    held
}

fn node(bone: &Bone) -> Value {
    json!({
        "name": bone.name,
        "rotation": rotation(&bone.pose).map(|v| v as f32),
        "translation": metres(bone.pose.translation),
        "scale": turned(bone.pose.scale),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_named_by_the_way_from_the_mesh() {
        for (from, to, wanted) in [
            ("a/b/M.uasset", "a/b/T.png", "T.png"),
            ("a/b/M.uasset", "a/c d/T#1.png", "../c%20d/T%231.png"),
            ("M.uasset", "x/T.png", "x/T.png"),
            ("a/M.uasset", "é.png", "../%C3%A9.png"),
        ] {
            assert_eq!(way(from, to), wanted);
        }
    }

    #[test]
    fn weights_make_up_a_whole_and_keep_their_order() {
        for held in [vec![(3, 40_000), (9, 25_000)], vec![(1, 1), (2, 1), (3, 1)], vec![], vec![(7, 65_535)]] {
            let made = weighed(&held);
            assert_eq!(made.iter().map(|&(_, weight)| u32::from(weight)).sum::<u32>(), 65_535);
            assert!(made.iter().map(|held| held.0).eq(held.iter().map(|held| held.0)) || held.is_empty());
        }
    }
}
