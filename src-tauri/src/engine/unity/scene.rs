// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The objects of a scene: what lies in one, where, and what the game draws of it.

use super::classes::{LEVELS, MESH_FILTER, MESH_RENDERER, SKINNED_RENDERER, TRANSFORMS};
use super::hand::{Hand, Object};
use crate::assets::model::Bone;
use crate::assets::place::Pose;
use crate::fault::Fault;
use anyhow::{ensure, Context, Result};
use std::collections::{HashMap, HashSet};
use urtext_unity::assets;
use urtext_unity::{Opened, Reference, Skeleton, SkinnedRenderer, Struct, Transform, Value};

/// The most objects of a scene that make up a model.
const NODES: usize = 20_000;

/// The way of casting shadows in which a renderer is not seen itself.
const SHADOW_ALONE: i64 = 3;

/// An object of a scene, with its place.
pub struct Node {
    pub bone: Bone,
    /// The number of its transform.
    transform: i64,
    /// Whether the game shows it, going by it and those it lies in.
    active: bool,
    /// The class and the number of each of its components.
    components: Vec<(i32, i64)>,
}

/// What draws a mesh: the mesh, its materials, and what moves it.
pub struct Drawn {
    pub mesh: Option<Reference>,
    pub materials: Vec<Option<Reference>>,
    /// The place in the model of each of the mesh's bones.
    pub bones: Vec<Option<usize>>,
    /// The place of the object it belongs to.
    pub node: Option<usize>,
    /// Whether it only throws a shadow.
    pub shadow: bool,
    /// Whether it shows every section of the mesh. The game leaves out those without a material, and shadows are not drawn.
    pub every: bool,
}

pub fn ours(pose: &assets::Pose) -> Pose {
    Pose { rotation: pose.rotation, translation: pose.translation, scale: pose.scale }
}

/// Returns the bones as Urtext has them, or `None` if one comes before its parent.
pub fn skeleton(bones: &[Bone]) -> Option<Skeleton> {
    let mut skeleton = Skeleton::default();
    for bone in bones {
        let Pose { rotation, translation, scale } = bone.pose;
        let parent = bone.parent.map(|parent| parent as u32);
        skeleton.add(bone.name.clone(), parent, assets::Pose { rotation, translation, scale })?;
    }
    Some(skeleton)
}

/// Returns the references of the array `name`, each itself or in a struct of one field. One to nothing is `None`.
fn listed(fields: &Struct, name: &str) -> Vec<Option<Reference>> {
    let Some(Value::Array(held)) = fields.get(name) else { return Vec::new() };
    let one = |value| match value {
        Value::Object(to) => to,
        Value::Struct(held) => match held.fields().last()?.1 {
            Value::Object(to) => to,
            _ => None,
        },
        _ => None,
    };
    held.iter().map(one).collect()
}

/// Whether a renderer throws a shadow and is not seen itself.
fn is_shadow(renderer: &Struct) -> bool {
    match renderer.get("m_CastShadows") {
        Some(Value::Unsigned(n)) => n as i64 == SHADOW_ALONE,
        Some(Value::Int(n)) => n == SHADOW_ALONE,
        _ => false,
    }
}

/// Whether a switch is on. An object that lacks it is as if it were.
fn on(fields: &Struct, name: &str) -> bool {
    match fields.get(name) {
        Some(Value::Bool(on)) => on,
        Some(Value::Unsigned(n)) => n != 0,
        Some(Value::Int(n)) => n != 0,
        _ => true,
    }
}

/// Splits a name that ends with a level of detail, such as `_LOD1`, as Unity asks for in the files that it makes levels from.
/// The nearest is 0.
pub fn level(name: &str) -> Option<(&str, u32)> {
    let (rest, level) = name.rsplit_once('_')?;
    let (word, number) = level.split_at_checked(3)?;
    let is_level = word.eq_ignore_ascii_case("LOD") && number.bytes().all(|byte| byte.is_ascii_digit());
    Some((rest, number.parse().ok().filter(|_| is_level)?))
}

impl Hand<'_> {
    /// Whether an object of a scene draws a mesh, or one that lies in it does.
    pub fn is_model(&mut self, file: &Opened, id: i64) -> Result<bool> {
        let mut drawn = false;
        self.descend(file, id, &mut |node| {
            drawn = node.components.iter().any(|(class, _)| [SKINNED_RENDERER, MESH_FILTER].contains(class));
            !drawn
        })?;
        Ok(drawn)
    }

    /// Returns the components of an object of a scene and of all that lie in it.
    pub fn components(&mut self, file: &Opened, id: i64) -> Result<Vec<(Opened, i64)>> {
        let mut found = Vec::new();
        self.descend(file, id, &mut |node| {
            found.extend(node.components.iter().map(|&(_, id)| (file.clone(), id)));
            true
        })?;
        Ok(found)
    }

    /// Hands an object of a scene and all that lie in it to `tell`, each after the one it lies in, until that returns
    /// `false`.
    pub fn descend(&mut self, file: &Opened, id: i64, tell: &mut dyn FnMut(Node) -> bool) -> Result<()> {
        let (mut left, mut met, mut next) = (vec![(id, None, true)], HashSet::new(), 0);
        while let Some((id, parent, active)) = left.pop() {
            let object = self.load(file, id)?;
            let fields = object.fields()?;
            let name = match fields.get("m_Name") {
                Some(Value::Text(name)) => name.to_owned(),
                _ => String::new(),
            };
            let active = active && on(&fields, "m_IsActive");
            let components = listed(&fields, "m_Component").into_iter().flatten().filter(|to| to.file == 0);
            let components: Vec<_> = components.map(|to| (self.class_of(file, to.id), to.id)).collect();
            let Some(&(_, transform)) = components.iter().find(|(class, _)| TRANSFORMS.contains(class)) else {
                continue;
            };
            let held = self.load(file, transform)?;
            let fields = held.fields()?;
            let place = Transform::read(&fields)?.context("an object has no place").context(Fault::DamagedModel)?;
            let bone = Bone { name, parent, pose: ours(&place.pose) };
            met.insert(transform);
            if !tell(Node { bone, transform, active, components }) {
                return Ok(());
            }
            // The last is taken first.
            for child in listed(&fields, "m_Children").into_iter().flatten().rev().filter(|to| to.file == 0) {
                // A damaged file can list one many times, or itself.
                if !met.insert(child.id) {
                    continue;
                }
                ensure!(met.len() < NODES, Fault::LargeModel);
                let held = self.load(file, child.id)?;
                if let Some(Value::Object(Some(owner))) = held.fields()?.get("m_GameObject") {
                    left.push((owner.id, Some(next), active));
                }
            }
            next += 1;
        }
        Ok(())
    }

    /// Returns an object of a scene and all that lie in it.
    pub fn nodes(&mut self, object: &Object) -> Result<Vec<Node>> {
        let mut nodes = Vec::new();
        self.descend(&object.file, object.id, &mut |node| {
            nodes.push(node);
            true
        })?;
        ensure!(nodes.len() <= usize::from(u16::MAX), Fault::LargeModel);
        Ok(nodes)
    }

    /// Returns what the game draws of `nodes` from near.
    pub fn draws(&mut self, file: &Opened, nodes: &[Node]) -> Result<Vec<Drawn>> {
        let places: HashMap<i64, usize> = nodes.iter().zip(0..).map(|(node, at)| (node.transform, at)).collect();
        // A model may be made to be shown by the game later. Then nothing of it is active.
        let any = !nodes.iter().any(|node| node.active);
        let distant = self.distant(file, nodes)?;
        let mut drawn = Vec::new();
        for (at, node) in nodes.iter().enumerate().filter(|(_, node)| any || node.active) {
            let of = |wanted: i32| node.components.iter().find(|(class, _)| *class == wanted).map(|&(_, id)| id);
            if let Some(id) = of(SKINNED_RENDERER).filter(|id| !distant.contains(id)) {
                let held = self.load(file, id)?;
                let fields = held.fields()?;
                let renderer = SkinnedRenderer::read(&fields)?
                    .context("a renderer cannot be read")
                    .context(Fault::DamagedModel)?;
                let bone = |to: &Option<Reference>| places.get(&to.filter(|to| to.file == 0)?.id).copied();
                let bones = renderer.bones.iter().map(bone).collect();
                if on(&fields, "m_Enabled") {
                    drawn.push(Drawn {
                        mesh: renderer.mesh,
                        materials: renderer.materials,
                        bones,
                        node: Some(at),
                        shadow: is_shadow(&fields),
                        every: false,
                    });
                }
            }
            if let (Some(filter), Some(id)) = (of(MESH_FILTER), of(MESH_RENDERER).filter(|id| !distant.contains(id))) {
                let (filter, renderer) = (self.load(file, filter)?, self.load(file, id)?);
                let (filter, fields) = (filter.fields()?, renderer.fields()?);
                let Some(Value::Object(mesh)) = filter.get("m_Mesh") else { continue };
                let materials = listed(&fields, "m_Materials");
                if on(&fields, "m_Enabled") {
                    drawn.push(Drawn {
                        mesh,
                        materials,
                        bones: Vec::new(),
                        node: Some(at),
                        shadow: is_shadow(&fields),
                        every: false,
                    });
                }
            }
        }
        Ok(drawn)
    }

    /// Returns the numbers of the renderers that draw an object only from afar.
    fn distant(&mut self, file: &Opened, nodes: &[Node]) -> Result<HashSet<i64>> {
        let (mut near, mut far) = (HashSet::new(), HashSet::new());
        for &(_, id) in nodes.iter().flat_map(|node| &node.components).filter(|(class, _)| *class == LEVELS) {
            let held = self.load(file, id);
            let Some(fields) = held.as_ref().ok().and_then(|held| held.fields().ok()) else {
                // The game does not say how it stores the levels. The names of the objects tell as much.
                let mut nearest = HashMap::new();
                for (name, level) in nodes.iter().filter_map(|node| level(&node.bone.name)) {
                    nearest.entry(name).and_modify(|held: &mut u32| *held = level.min(*held)).or_insert(level);
                }
                let is_far = |(name, level): (&str, u32)| nearest.get(name).is_some_and(|nearest| level > *nearest);
                let named = nodes.iter().filter(|node| level(&node.bone.name).is_some_and(is_far));
                far.extend(named.flat_map(|node| &node.components).map(|&(_, id)| id));
                continue;
            };
            let Some(Value::Array(levels)) = fields.get("m_LODs") else { continue };
            for (at, level) in levels.iter().enumerate() {
                let Value::Struct(level) = level else { continue };
                let held = listed(&level, "renderers").into_iter().flatten().map(|to| to.id);
                if at == 0 {
                    near.extend(held)
                } else {
                    far.extend(held)
                }
            }
        }
        Ok(&far - &near)
    }
}

#[cfg(test)]
mod tests {
    use super::level;

    #[test]
    fn a_name_can_end_with_a_level_of_detail() {
        assert_eq!([level("Hat_Brim_LOD0"), level("Hat_Lod12")], [Some(("Hat_Brim", 0)), Some(("Hat", 12))]);
        assert_eq!(["Hat_LOD", "Hat_LODGE", "Hat_LOD0123x", "Hat_1", "LOD1"].map(level), [None; 5]);
    }
}
