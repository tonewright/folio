// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Which mesh a renderer shows, and what shows a mesh that is opened by itself.
//!
//! A mesh says neither its bones' names nor its materials; what shows it does. That can refer to it, but a game can also keep the
//! renderers of its models empty, and give each the mesh that is called like its object once it shows the model. The bones that a
//! mesh names then tell whether it was made for a model.

use super::called::{before, has};
use super::classes::SKINNED_RENDERER;
use super::hand::{Hand, Object};
use super::index::At;
use super::scene::{bones, level, Drawn, Scene};
use super::Drawers;
use crate::assets::model::Bone;
use urtext_unity::{Mesh, SkinnedRenderer};

/// The most meshes, or models, that are read to find one that fits.
const TRIED: usize = 12;
/// The most renderers of one file on disk that are read to find those that draw its meshes.
const RENDERERS: usize = 20_000;

/// What shows a mesh.
pub struct Wearer {
    /// The bones that `drawn` tells the places of. None if no bone moves the mesh.
    pub bones: Vec<Bone>,
    pub drawn: Drawn,
}

/// Returns the place in a scene of each bone of a mesh that is called `name`, like the scene's object at `node`, or `None` if
/// the mesh was made for another. One without bones has to have the name of the scene in its own as well.
fn fitted(mesh: &Mesh, name: &str, scene: &Scene, node: usize) -> Option<Vec<Option<usize>>> {
    let rest = before(name, &scene.bones.get(node)?.name)?;
    if mesh.bone_hashes.is_empty() {
        return has(rest, &scene.bones[0].name).then(Vec::new);
    }
    let joints = scene.skeleton.joints_of(&mesh.bone_hashes);
    joints.into_iter().map(|joint| joint.map(|joint| Some(joint as usize))).collect()
}

impl Hand<'_> {
    /// Returns the mesh that `drawn` shows in a scene, and that with the bones of the mesh.
    pub fn shape(&mut self, scene: &Scene, drawn: &Drawn) -> Option<(Object, Drawn)> {
        if let Some(mesh) = drawn.mesh {
            // A mesh of the engine itself, such as a cube, lies in no file of the game.
            return Some((self.followed(&drawn.file, mesh).ok()?, drawn.clone()));
        }
        let (node, game) = (drawn.node?, self.game);
        let (model, object) = (&scene.bones[0].name, &scene.bones.get(node)?.name);
        let found = game.held.called().meshes(game.held.files.catalogue(), model, object);
        for at in found.into_iter().filter(|&at| game.sees(at)).take(TRIED) {
            if !self.may_search() {
                return None;
            }
            let Ok(object) = self.at(at) else { continue };
            let bones = object.loaded.fields().ok().and_then(|fields| {
                let mesh = Mesh::read(&fields).ok()??;
                fitted(&mesh, mesh.name, scene, node)
            });
            if let Some(bones) = bones {
                return Some((object, Drawn { bones, ..drawn.clone() }));
            }
        }
        None
    }

    /// Finds what shows a mesh: a renderer near it, or a model with a name like its own.
    pub fn wearer(&mut self, mesh: &Object) -> Option<Wearer> {
        self.near(mesh).or_else(|| self.alike(mesh))
    }

    /// Reads a renderer by its place among the assets.
    fn renderer(&mut self, at: At) -> Option<(Object, SkinnedRenderer)> {
        let object = self.at(at).ok()?;
        let renderer = SkinnedRenderer::read(&object.loaded.fields().ok()?).ok()??;
        Some((object, renderer))
    }

    /// Finds a renderer that draws `mesh` among those in the same file on disk.
    fn near(&mut self, mesh: &Object) -> Option<Wearer> {
        let (at, held) = (mesh.at?, &self.game.held);
        let page = held.index.page(at);
        let drawers = held.drawers.get(page)?.get_or_init(|| self.drawers(page));
        let (Object { file, .. }, renderer) = self.renderer(*drawers.get(&at)?)?;
        let rig = held.files.skeleton(&file, &renderer.bones, &mut self.worker);
        let mut wearer = Wearer { bones: Vec::new(), drawn: Drawn::alone(file, renderer.materials) };
        // A mesh whose bones are elsewhere is still worth showing.
        if let Ok(rig) = rig {
            wearer.bones = bones(&rig.skeleton);
            wearer.drawn.bones = rig.joints.iter().map(|joint| joint.map(|joint| joint as usize)).collect();
        }
        Some(wearer)
    }

    /// Reads which renderer of a file on disk draws each mesh. One in the file of the mesh itself goes before others.
    fn drawers(&mut self, page: usize) -> Drawers {
        let held = &self.game.held;
        let class = |at: &At| held.asset(*at).is_some_and(|asset| asset.class == SKINNED_RENDERER);
        let mut found = Drawers::new();
        for at in held.index.on(page).filter(class).take(RENDERERS) {
            let Some((Object { file, .. }, renderer)) = self.renderer(at) else { continue };
            let Some(to) = renderer.mesh else { continue };
            let Ok(target) = held.files.follow(&file, to, &mut self.worker) else { continue };
            let Some(mesh) = held.index.numbered(target.file.id(), target.id) else { continue };
            let drawer = found.entry(mesh).or_insert(at);
            if target.file.id() == file.id() && held.asset(*drawer).is_some_and(|asset| asset.file != file.id()) {
                *drawer = at;
            }
        }
        found
    }

    /// Finds a model that shows a mesh among those with a name like its own.
    fn alike(&mut self, object: &Object) -> Option<Wearer> {
        let fields = object.loaded.fields().ok()?;
        let mesh = Mesh::read(&fields).ok()??;
        // Every level of detail is drawn alike.
        let nearest = level(mesh.name).map_or(mesh.name, |(rest, _)| rest);
        let game = self.game;
        let found = game.held.called().models(game.held.files.catalogue(), nearest);
        for at in found.into_iter().filter(|&at| game.sees(at)).take(TRIED) {
            let Some(scene) = self.at(at).ok().and_then(|model| self.scene(&model).ok()) else { continue };
            if let Some(drawn) = self.worn(object, &mesh, nearest, &scene) {
                // A mesh that no bone moves needs neither the objects of the model nor its place there.
                let still = drawn.bones.is_empty();
                let drawn = Drawn { node: drawn.node.filter(|_| !still), ..drawn };
                return Some(Wearer { bones: if still { Vec::new() } else { scene.bones }, drawn });
            }
        }
        None
    }

    /// Returns what shows a mesh in a scene: a renderer that refers to it, or one without a mesh that it was made for. The mesh is
    /// called `nearest`, too, without its level of detail.
    fn worn(&mut self, object: &Object, mesh: &Mesh, nearest: &str, scene: &Scene) -> Option<Drawn> {
        // What is seen has the materials of the mesh, and what throws its shadow may have others.
        let (shadows, seen): (Vec<_>, Vec<_>) = scene.drawn.iter().partition(|drawn| drawn.shadow);
        for drawn in seen.into_iter().chain(shadows) {
            if let Some(to) = drawn.mesh {
                if object.at.is_some() && self.leads(&drawn.file, to) == object.at {
                    return Some(drawn.clone());
                }
                continue;
            }
            let Some((node, bone)) = drawn.node.and_then(|at| Some((at, scene.bones.get(at)?))) else { continue };
            let called = [mesh.name, nearest].into_iter().find(|name| before(name, &bone.name).is_some());
            let Some(name) = called else { continue };
            if !self.may_search() {
                return None;
            }
            if let Some(bones) = fitted(mesh, name, scene, node) {
                return Some(Drawn { bones, ..drawn.clone() });
            }
        }
        None
    }
}
