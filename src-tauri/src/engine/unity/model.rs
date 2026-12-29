// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Meshes, and whole models: what an object of a scene and all that lie in it draw, each where it is.
//!
//! A mesh alone says neither its bones' names nor its materials. The renderer that draws it does.

use super::classes::{GAME_OBJECT, MESH, SKINNED_RENDERER};
use super::hand::{Hand, Object};
use super::scene::{ours, skeleton, Drawn};
use crate::assets::model::{Axes, Bone, Front, Model, Slot, Up, COORDINATES, TOO_FEW};
use crate::assets::place::{moved, product, whole, Matrix};
use crate::fault::Fault;
use crate::names::stem;
use anyhow::{ensure, Context, Result};
use std::collections::HashMap;
use urtext_unity::assets::{self, Section, Topology, Vertices};
use urtext_unity::{FileId, Mesh, Opened, Skeleton, SkinnedRenderer};

/// The most renderers of one file on disk that are read to find those that draw its meshes.
const RENDERERS: usize = 20_000;

const AXES: Axes = Axes { up: Up::Y, front: Front::Z, metre: 1., lowest_first: true };

/// The renderer that draws each mesh, both by the file that holds them and their number there.
pub type Drawers = HashMap<(FileId, i64), (FileId, i64)>;

fn joints(skeleton: &Skeleton) -> Vec<Bone> {
    let joint = |joint: &assets::Joint| Bone {
        name: joint.name.clone(),
        parent: joint.parent.map(|parent| parent as usize),
        pose: ours(&joint.pose),
    };
    skeleton.joints().iter().map(joint).collect()
}

impl Hand<'_> {
    pub fn modelled(&mut self, path: &str) -> Result<Model> {
        let object = self.object(path)?;
        let mut model = Model::new(AXES);
        if object.class == GAME_OBJECT {
            self.assemble(&object, &mut model, false)?;
            if model.parts.is_empty() {
                // Then what the game leaves out is all there is to show.
                model = Model::new(AXES);
                self.assemble(&object, &mut model, true)?;
            }
        } else {
            self.alone(object, &mut model)?;
        }
        ensure!(!model.parts.is_empty(), Fault::ModelNotInstalled);
        Ok(model)
    }

    /// Returns the bones of a model without reading its vertices.
    pub fn joints(&mut self, path: &str) -> Result<Vec<Bone>> {
        let object = self.object(path)?;
        let mut bones = Vec::new();
        if object.class == GAME_OBJECT {
            self.descend(&object.file, object.id, &mut |node| {
                bones.push(node.bone);
                true
            })?;
        } else if let Some((file, renderer)) = self.renderer(&object) {
            let rig = self.game.held.files.skeleton(&file, &renderer.bones, &mut self.worker)?;
            bones = joints(&rig.skeleton);
        } else if let Some((_, objects, _)) = self.wearer(&object) {
            bones = objects;
        }
        Ok(bones)
    }

    /// Adds every mesh that an object of a scene and those in it draw, with what is not seen in the game if `every` is set.
    fn assemble(&mut self, object: &Object, model: &mut Model, every: bool) -> Result<()> {
        let file = &object.file;
        let nodes = self.nodes(object)?;
        let drawn = self.draws(file, &nodes)?;
        model.bones = nodes.into_iter().map(|node| node.bone).collect();
        let whole = whole(&model.bones, model.bones.iter().map(|bone| bone.pose))?;
        let skeleton = skeleton(&model.bones).context(Fault::DamagedModel)?;
        for mut drawn in drawn.into_iter().filter(|drawn| every || !drawn.shadow) {
            drawn.every = every;
            let Some(mesh) = self.shape(file, &skeleton, &mut drawn) else { continue };
            self.add(model, &mesh, file, &drawn, &whole)?;
        }
        Ok(())
    }

    /// Adds a mesh by itself, with the bones and the materials of a renderer that draws it, if one lies near.
    fn alone(&mut self, mesh: Object, model: &mut Model) -> Result<()> {
        ensure!(mesh.class == MESH, Fault::NotAModel);
        let mut from = mesh.file.clone();
        let mut drawn =
            Drawn { mesh: None, materials: Vec::new(), bones: Vec::new(), node: None, shadow: false, every: true };
        if let Some((file, renderer)) = self.renderer(&mesh) {
            // A mesh whose bones are elsewhere is still worth showing.
            if let Ok(rig) = self.game.held.files.skeleton(&file, &renderer.bones, &mut self.worker) {
                model.bones = joints(&rig.skeleton);
                drawn.bones = rig.joints.iter().map(|joint| joint.map(|joint| joint as usize)).collect();
            }
            (drawn.materials, from) = (renderer.materials, file);
        } else if let Some(worn) = self.wearer(&mesh) {
            (from, model.bones, drawn) = worn;
            drawn.every = true;
        }
        let whole = whole(&model.bones, model.bones.iter().map(|bone| bone.pose))?;
        self.add(model, &mesh, &from, &drawn, &whole)
    }

    /// Finds a renderer that draws `mesh` among those in the same file on disk.
    fn renderer(&mut self, mesh: &Object) -> Option<(Opened, SkinnedRenderer)> {
        let held = &self.game.held;
        let page = held.index.page(mesh.at?);
        let drawers = held.drawers.get(page)?.get_or_init(|| self.drawers(page));
        let &(file, id) = drawers.get(&(mesh.file.id(), mesh.id))?;
        let file = held.files.open(file, &mut self.worker).ok()?;
        let loaded = held.files.load(&file, id, &mut self.worker).ok()?;
        let renderer = SkinnedRenderer::read(&loaded.fields().ok()?).ok()??;
        Some((file, renderer))
    }

    /// Reads which renderer of a file on disk draws each mesh. One in the file of the mesh itself goes before others.
    fn drawers(&mut self, page: usize) -> Drawers {
        let held = &self.game.held;
        let of = |at: u32| held.files.catalogue().asset(at as usize);
        let renderers = held.index.on(page).filter_map(of).filter(|asset| asset.class == SKINNED_RENDERER);
        let mut found = Drawers::new();
        for asset in renderers.take(RENDERERS) {
            let mut mesh = || {
                let file = held.files.open(asset.file, &mut self.worker).ok()?;
                let loaded = held.files.load(&file, asset.id, &mut self.worker).ok()?;
                let to = SkinnedRenderer::read(&loaded.fields().ok()?).ok()??.mesh?;
                if to.file == 0 {
                    return Some((file.id(), to.id));
                }
                let target = held.files.follow(&file, to, &mut self.worker).ok()?;
                Some((target.file.id(), target.id))
            };
            let Some(mesh) = mesh() else { continue };
            let drawer = found.entry(mesh).or_insert((asset.file, asset.id));
            if drawer.0 != mesh.0 && asset.file == mesh.0 {
                *drawer = (asset.file, asset.id);
            }
        }
        found
    }

    /// Adds a mesh as `drawn` says, whose references lead from `from`. `whole` has the place of each bone of the model.
    fn add(
        &mut self,
        model: &mut Model,
        object: &Object,
        from: &Opened,
        drawn: &Drawn,
        whole: &[Matrix],
    ) -> Result<()> {
        let fields = object.loaded.fields()?;
        let Some(mesh) = Mesh::read(&fields)? else { return Ok(()) };
        let mut bytes = Vec::new();
        let vertices = mesh.vertices(self.fetched(&object.file, &mesh.data, &mut bytes)?)?;
        // Where each bone of the mesh takes a vertex while it rests.
        let bind = |bind: &[[f32; 4]; 4]| -> Matrix { std::array::from_fn(|row| bind[row].map(f64::from)) };
        let rest = drawn.bones.iter().zip(&mesh.bind_poses);
        let rest: Vec<_> = rest.map(|(at, held)| Some((((*at)?), product(whole.get((*at)?)?, &bind(held))))).collect();
        let own = drawn.node.and_then(|at| Some((at, *whole.get(at)?)));

        // A mirrored object turns its triangles over.
        let mirrored = own.is_some_and(|(_, place)| rest.is_empty() && is_mirrored(&place));
        let (first, mut held) = (model.positions.len(), Vec::new());
        for vertex in 0..vertices.count() {
            let of = vertices.influences(vertex);
            held.clear();
            held.extend(of.filter_map(|held| Some((rest.get(held.bone as usize)?.as_ref()?, held.weight))));
            let at = vertices.position(vertex).context(TOO_FEW).context(Fault::DamagedModel)?;
            let normal = vertices.normal(vertex).unwrap_or_default();
            let place = if held.is_empty() { own.map(|(_, place)| place) } else { Some(mixed(&held)) };
            match place {
                Some(place) => model.vertex(moved(&place, at), turned(&place, normal))?,
                None => model.vertex(at, normal)?,
            }
            if !model.bones.is_empty() {
                let bones = held.iter().map(|((bone, _), weight)| (*bone as u16, share(*weight)));
                let own = own.filter(|_| held.is_empty()).map(|(node, _)| (node as u16, u16::MAX));
                model.influences.push(bones.chain(own));
            }
        }
        coordinates(model, first, &vertices);
        let shown = if drawn.every { mesh.sections.len() } else { drawn.materials.len() };
        for (at, section) in mesh.sections.iter().enumerate().take(shown) {
            let to = drawn.materials.get(at).copied().flatten();
            if !drawn.every && to.is_some_and(|to| self.is_shadow(from, to)) {
                continue;
            }
            let material = to.and_then(|to| self.exact(from, to));
            let name = material.as_deref().map_or(mesh.name, stem).to_owned();
            let same = |slot: &Slot| slot.material == material && slot.name == name;
            let slot = model.slots.iter().position(same).unwrap_or_else(|| {
                model.slots.push(Slot { name, material });
                model.slots.len() - 1
            });
            let slot = u16::try_from(slot).context(Fault::LargeModel)?;
            model.part(slot, first, corners(&mesh, section, mirrored)?.into_iter())?;
        }
        Ok(())
    }
}

/// Whether a matrix turns a shape into its mirror image.
fn is_mirrored([a, b, c]: &Matrix) -> bool {
    let across = [b[1] * c[2] - b[2] * c[1], b[2] * c[0] - b[0] * c[2], b[0] * c[1] - b[1] * c[0]];
    a.iter().zip(across).map(|(a, v)| a * v).sum::<f64>() < 0.
}

/// Returns a weight between 0 and 1 as one of 65,535 parts.
fn share(weight: f32) -> u16 {
    (weight.clamp(0., 1.) * f32::from(u16::MAX)).round() as u16
}

/// Mixes where several bones take a vertex by their weights.
fn mixed(held: &[(&(usize, Matrix), f32)]) -> Matrix {
    let whole: f64 = held.iter().map(|(_, weight)| f64::from(*weight)).sum();
    let mut mixed = Matrix::default();
    for ((_, place), weight) in held {
        let share = f64::from(*weight) / whole;
        mixed.iter_mut().flatten().zip(place.iter().flatten()).for_each(|(sum, v)| *sum += v * share);
    }
    mixed
}

/// Returns where a matrix turns a normal, of length 1.
fn turned(place: &Matrix, normal: [f32; 3]) -> [f32; 3] {
    let still = place.map(|[a, b, c, _]| [a, b, c, 0.]);
    let normal = moved(&still, normal);
    let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
    normal.map(|v| if length > 1e-12 { v / length } else { 0. })
}

/// Adds the coordinates of the vertices from `first` on. A mesh that lacks a set that others have gets zeros.
fn coordinates(model: &mut Model, first: usize, vertices: &Vertices) {
    let has = |set: usize| vertices.uv(0, set as u8).is_some();
    let sets = (0..COORDINATES).filter(|&set| has(set)).map(|set| set + 1).max().unwrap_or(0);
    while model.coordinates.len() < sets {
        model.coordinates.push(vec![[0.; 2]; first]);
    }
    for (set, held) in model.coordinates.iter_mut().enumerate() {
        held.extend((0..vertices.count()).map(|vertex| {
            vertices.uv(vertex, set as u8).filter(|uv| uv.iter().all(|v| v.is_finite())).unwrap_or_default()
        }));
    }
}

/// Returns the corners of the triangles of a section, which Unity has clockwise, turned to go the other way unless the object
/// is `mirrored`. A section of lines or points has none.
fn corners(mesh: &Mesh, section: &Section, mirrored: bool) -> Result<Vec<u32>> {
    let held = mesh.indices(section)?;
    ensure!(held.len() <= crate::assets::model::INDICES, Fault::LargeModel);
    let mut corners: Vec<u32> = match section.topology {
        Topology::Triangles => held.collect(),
        Topology::Quads => {
            let held: Vec<_> = held.collect();
            held.as_chunks().0.iter().flat_map(|&[a, b, c, d]| [a, b, c, a, c, d]).collect()
        }
        Topology::TriangleStrip => {
            let held: Vec<_> = held.collect();
            let turn = |(at, three): (usize, &[u32])| match at % 2 {
                0 => [three[0], three[1], three[2]],
                _ => [three[1], three[0], three[2]],
            };
            held.windows(3).enumerate().flat_map(turn).collect()
        }
        _ => Vec::new(),
    };
    if !mirrored {
        corners.as_chunks_mut::<3>().0.iter_mut().for_each(|three| three.swap(1, 2));
    }
    Ok(corners)
}
