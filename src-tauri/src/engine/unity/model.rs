// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Meshes, and whole models: what an object of a scene and all that lie in it draw, each where it is.

use super::classes::{GAME_OBJECT, MESH};
use super::hand::{Hand, Object};
use super::scene::{Drawn, Scene};
use super::wearer::Wearer;
use crate::assets::model::{coordinate, Axes, Bone, Front, Model, Slot, Up, COORDINATES, TOO_FEW};
use crate::assets::place::{moved, product, whole, Matrix};
use crate::fault::Fault;
use crate::names::stem;
use anyhow::{ensure, Context, Result};
use urtext_unity::assets::{Section, Topology, Vertices};
use urtext_unity::Mesh;

const AXES: Axes = Axes { up: Up::Y, front: Front::Z, metre: 1., lowest_first: true };

impl Hand<'_> {
    pub fn modelled(&mut self, path: &str) -> Result<Model> {
        let object = self.object(path)?;
        let model = if object.class == GAME_OBJECT {
            let scene = self.scene(&object)?;
            let model = self.assemble(&scene, false)?;
            // If the game shows nothing of it, what it leaves out is all there is to show.
            if model.parts.is_empty() {
                self.search_anew();
                self.assemble(&scene, true)?
            } else {
                model
            }
        } else {
            self.alone(object)?
        };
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
        } else if let Some(wearer) = self.wearer(&object) {
            bones = wearer.bones;
        }
        Ok(bones)
    }

    /// Returns every mesh of a scene as one model, with what is not seen in the game if `all` is set.
    fn assemble(&mut self, scene: &Scene, all: bool) -> Result<Model> {
        let mut model = Model::new(AXES);
        model.bones = scene.bones.clone();
        let whole = whole(&model.bones, model.bones.iter().map(|bone| bone.pose))?;
        for drawn in scene.drawn.iter().filter(|drawn| all || !drawn.shadow) {
            let Some((mesh, drawn)) = self.shape(scene, drawn) else { continue };
            self.add(&mut model, &mesh, &drawn, &whole, all)?;
        }
        Ok(model)
    }

    /// Returns a mesh by itself, with the bones and the materials of what shows it, if that is found.
    fn alone(&mut self, mesh: Object) -> Result<Model> {
        ensure!(mesh.class == MESH, Fault::NotAModel);
        let mut model = Model::new(AXES);
        let alone = || Wearer { bones: Vec::new(), drawn: Drawn::alone(mesh.file.clone(), Vec::new()) };
        let Wearer { bones, drawn } = self.wearer(&mesh).unwrap_or_else(alone);
        model.bones = bones;
        let whole = whole(&model.bones, model.bones.iter().map(|bone| bone.pose))?;
        self.add(&mut model, &mesh, &drawn, &whole, true)?;
        Ok(model)
    }

    /// Adds a mesh as `drawn` says, with what is not seen in the game if `all` is set. `whole` has the place of each bone of the
    /// model.
    fn add(&mut self, model: &mut Model, object: &Object, drawn: &Drawn, whole: &[Matrix], all: bool) -> Result<()> {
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
        let shown = if all { mesh.sections.len() } else { drawn.materials.len() };
        for (at, section) in mesh.sections.iter().enumerate().take(shown) {
            let to = drawn.materials.get(at).copied().flatten();
            if !all && to.is_some_and(|to| self.is_shadow(&drawn.file, to)) {
                continue;
            }
            let material = to.and_then(|to| self.exact(&drawn.file, to));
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
        held.extend((0..vertices.count()).map(|vertex| coordinate(vertices.uv(vertex, set as u8))));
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
