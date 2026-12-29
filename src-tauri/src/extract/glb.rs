// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as a binary glTF file: its triangles by material, its bones and the pictures it shows.

use super::space::{columns, inverses, metres, rotation, turned};
use super::task::Task;
use crate::assets::look::Coverage;
use crate::assets::model::Model;
use anyhow::{Context, Result};
use inlay::bin::JointWidth;
use inlay::{Bin, Dimensions, Glb};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use urtext_unreal::assets::Bone;

/// The bones of one set of weights. A vertex with more has further sets.
const SET: usize = 4;

/// Returns the file of the mesh at `path`. The pictures of its materials are written beside it, each where its own package
/// lies, and named by the way there.
pub fn made(task: &Task, path: &str, model: &Model) -> Result<Glb<'static>> {
    let (mut file, attributes, corners) = drawn(model).context("This model is too large.")?;
    let mut materials = Materials::default();
    let part = |(&(slot, _), indices)| json!({ "attributes": attributes, "indices": indices, "material": materials.of(task, path, model, slot) });
    let primitives: Vec<_> = model.parts.iter().zip(corners).map(part).collect();

    let name = task.named(path, "glb");
    let name = name.rsplit('/').next().and_then(|name| name.strip_suffix(".glb")).unwrap_or_default();
    let mut nodes: Vec<Value> = model.bones.iter().map(node).collect();
    for (at, bone) in model.bones.iter().enumerate() {
        if let Some(parent) = bone.parent {
            let parent = nodes.get_mut(usize::from(parent)).context("The skeleton of this model is damaged")?;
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
        let inverse: Vec<_> = inverses(&model.bones)?.iter().map(columns).collect();
        let joints: Vec<_> = (0..model.bones.len()).collect();
        document["skins"] = json!([{ "joints": joints, "inverseBindMatrices": file.inverse_binds(&inverse).context("The skeleton of this model is damaged")? }]);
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
    file.finish_glb(document).context("This model is too large.")
}

/// Returns the numbers of a mesh, with the attributes of its vertices and the indices of each part. They are checked where a
/// model is read, so this fails only if they do not fit in a file.
fn drawn(model: &Model) -> Result<(Bin<'static>, Map<String, Value>, Vec<usize>)> {
    let count = model.positions.len();
    let width = model.influences.iter().map(Vec::len).max().unwrap_or(0).next_multiple_of(SET);
    let vertex = 24 + 8 * model.coordinates.len() + 6 * width;
    let bytes = count.saturating_mul(vertex).saturating_add(4 * model.indices.len());
    let (mut file, mut attributes) = (Bin::with_capacity(bytes)?, Map::new());

    let place = vectors(&mut file, &model.positions, metres)?;
    let (low, high) = inlay::bounds(&model.positions)?;
    file.bound(place, &metres(low), &metres(high))?;
    attributes.insert("POSITION".into(), place.into());
    attributes.insert("NORMAL".into(), vectors(&mut file, &model.normals, |normal| unit(turned(normal)))?.into());
    for (set, held) in model.coordinates.iter().enumerate() {
        let place = file.floats(Dimensions::Vec2, count, |out| out.copy_from_slice(held.as_flattened()))?;
        attributes.insert(format!("TEXCOORD_{set}"), place.into());
    }
    if width > 0 {
        let (joints, weights) = weighed(&model.influences, width);
        file.influences(&mut attributes, &joints, &weights, width, JointWidth::Narrowest)?;
    }
    let parts = model.parts.iter().map(|(_, range)| file.indices(count, &model.indices[range.clone()]));
    let parts = parts.collect::<Result<_, _>>()?;
    Ok((file, attributes, parts))
}

/// Adds what `make` returns for each of `held`.
fn vectors(file: &mut Bin, held: &[[f32; 3]], make: impl Fn([f32; 3]) -> [f32; 3]) -> Result<usize> {
    let fill = |out: &mut [f32]| out.as_chunks_mut().0.iter_mut().zip(held).for_each(|(out, &held)| *out = make(held));
    Ok(file.floats(Dimensions::Vec3, held.len(), fill)?)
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

/// Returns `width` bones for each vertex and their weights, which make up a whole. A vertex without any follows the first.
fn weighed(influences: &[Vec<(u16, u16)>], width: usize) -> (Vec<u16>, Vec<f32>) {
    let (mut joints, mut weights) = (vec![0; influences.len() * width], vec![0.; influences.len() * width]);
    let vertices = joints.chunks_exact_mut(width).zip(weights.chunks_exact_mut(width));
    for (held, (joints, weights)) in influences.iter().zip(vertices) {
        let sum: f32 = held.iter().map(|&(_, weight)| f32::from(weight)).sum();
        if sum == 0. {
            weights[0] = 1.;
            continue;
        }
        for (at, &(bone, weight)) in held.iter().enumerate() {
            (joints[at], weights[at]) = (bone, f32::from(weight) / sum);
        }
    }
    (joints, weights)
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
        let held = [vec![(3, 40_000), (9, 25_000)], vec![(1, 1), (2, 1), (3, 1)], vec![], vec![(7, 0)]];
        let (joints, weights) = weighed(&held, 4);
        assert_eq!(joints, [3, 9, 0, 0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(weights.chunks(4).all(|held| (held.iter().sum::<f32>() - 1.).abs() < 1e-6), "{weights:?}");
        assert_eq!(weights[8..], [1., 0., 0., 0., 1., 0., 0., 0.]);
    }
}
