// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Meshes that no renderer refers to. A game can keep the renderers of its models empty, and give each the mesh that is
//! called like its object once it shows the model. The bones that a mesh names tell whether it was made for a model.

use super::classes::{GAME_OBJECT, MESH};
use super::hand::{Hand, Object};
use super::index::{hash, At, Index};
use super::scene::{level, skeleton, Drawn};
use crate::assets::model::Bone;
use std::cmp::Reverse;
use std::collections::HashMap;
use urtext_unity::{Catalogue, Mesh, Opened, Skeleton};

/// The most meshes, or models, that are read to find one that fits.
const TRIED: usize = 12;
/// The most that are read for all that one asset shows.
const SEARCHED: usize = 200;
/// The most words of a name that count.
const WORDS: usize = 64;
/// A word in more names of models than this tells nothing about any of them.
const COMMON: usize = 5_000;

/// What a word in one name alone counts, as a whole number.
const SCALE: f64 = 1e9;

/// The meshes and the models of a game by what they are called.
pub struct Called {
    /// Every mesh, in the order of their names read backwards.
    meshes: Vec<At>,
    /// The models that have a word in their name, by its hash.
    models: HashMap<u64, Vec<At>>,
}

fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split('_').filter(|word| !word.is_empty()).take(WORDS)
}

/// Returns what comes before `object` in the name of a mesh that is called like it, such as the name of its model.
fn before<'n>(mesh: &'n str, object: &str) -> Option<&'n str> {
    let rest = mesh.strip_suffix(object).filter(|_| !object.is_empty())?;
    if rest.is_empty() {
        Some(rest)
    } else {
        rest.strip_suffix('_')
    }
}

impl Called {
    pub fn new(catalogue: &Catalogue) -> Self {
        let (mut meshes, mut models) = (Vec::new(), HashMap::<_, Vec<_>>::new());
        for (asset, at) in catalogue.assets().zip(0..) {
            match asset.class {
                MESH => meshes.push((asset.name, at)),
                GAME_OBJECT => {
                    for word in words(asset.name) {
                        let held = models.entry(hash(word)).or_default();
                        // A name can have a word twice.
                        if held.last() != Some(&at) {
                            held.push(at);
                        }
                    }
                }
                _ => {}
            }
        }
        meshes.sort_by(|(a, _), (b, _)| a.bytes().rev().cmp(b.bytes().rev()));
        Self { meshes: meshes.into_iter().map(|(_, at)| at).collect(), models }
    }

    /// Returns the meshes called like `object`: those first that have the whole name of `model` in theirs, then those of just that
    /// name, then those that share the most words with the model.
    fn meshes(&self, catalogue: &Catalogue, index: &Index, model: &str, object: &str) -> Vec<At> {
        let name = |at: At| catalogue.asset(at as usize).map_or("", |asset| asset.name);
        let from = self.meshes.partition_point(|&at| name(at).bytes().rev().lt(object.bytes().rev()));
        let ends = self.meshes[from..].iter().take_while(|&&at| name(at).ends_with(object));
        let ranked = ends.filter_map(|&at| {
            let rest = before(name(at), object)?;
            let whole = before(rest, model).is_some();
            Some((Reverse((whole, rest.is_empty(), shared(rest, model))), rest.len(), at))
        });
        first(ranked.collect(), catalogue, index)
    }

    /// Returns the models with a name like that of `mesh`: those first that have their whole name in it, then those that share
    /// the rarest words with it, then those that share the most.
    fn models(&self, catalogue: &Catalogue, index: &Index, mesh: &str) -> Vec<At> {
        let mut found = HashMap::<At, f64>::new();
        for held in words(mesh).filter_map(|word| self.models.get(&hash(word))).filter(|held| held.len() <= COMMON) {
            held.iter().for_each(|&at| *found.entry(at).or_default() += 1. / held.len() as f64);
        }
        let within = format!("_{mesh}_");
        let ranked = found.into_iter().filter_map(|(at, rarity)| {
            let name = catalogue.asset(at as usize)?.name;
            let whole = if within.contains(&format!("_{name}_")) { name.len() } else { 0 };
            Some((Reverse((whole, (rarity * SCALE) as u64, shared(name, mesh))), name.len(), at))
        });
        first(ranked.collect(), catalogue, index)
    }
}

/// Returns how many words of `name` are in `other` too.
fn shared(name: &str, other: &str) -> usize {
    words(name).filter(|&word| words(other).any(|held| held == word)).count()
}

/// Returns the first of some assets by their rank and the length of their names. One that another replaces is left out.
fn first<T: Ord>(mut ranked: Vec<(T, usize, At)>, catalogue: &Catalogue, index: &Index) -> Vec<At> {
    ranked.sort_unstable();
    ranked.into_iter().map(|(.., at)| at).filter(|&at| index.sees(catalogue, at)).take(TRIED).collect()
}

/// Returns the place in the model of each bone of a mesh that is called `name`, like one of its objects, or `None` if the mesh
/// was made for another. One without bones has to have the name of the model in its own as well.
fn fitted(mesh: &Mesh, name: &str, skeleton: &Skeleton, model: &str, object: &str) -> Option<Vec<Option<usize>>> {
    let rest = before(name, object)?;
    if mesh.bone_hashes.is_empty() {
        return before(rest, model).map(|_| Vec::new());
    }
    let joints = skeleton.joints_of(&mesh.bone_hashes);
    joints.into_iter().map(|joint| joint.map(|joint| Some(joint as usize))).collect()
}

/// The file of a model, its objects, and what shows a mesh in it. A mesh that no bone moves needs neither those nor its place.
type Worn = (Opened, Vec<Bone>, Drawn);

fn worn(file: Opened, bones: Vec<Bone>, drawn: Drawn) -> Worn {
    if drawn.bones.is_empty() {
        (file, Vec::new(), Drawn { node: None, ..drawn })
    } else {
        (file, bones, drawn)
    }
}

impl Hand<'_> {
    /// Whether one more asset may be searched for what the last one shows. A damaged file could ask for any number.
    fn may_search(&mut self) -> bool {
        self.searched += 1;
        self.searched <= SEARCHED
    }

    /// Returns the mesh that `drawn` shows, whose references lead from `file`. `skeleton` has the objects of the model.
    pub fn shape(&mut self, file: &Opened, skeleton: &Skeleton, drawn: &mut Drawn) -> Option<Object> {
        if let Some(mesh) = drawn.mesh {
            // A mesh of the engine itself, such as a cube, lies in no file of the game.
            return self.followed(file, mesh).ok();
        }
        let bones = skeleton.joints();
        let (model, object) = (&bones.first()?.name, &bones.get(drawn.node?)?.name);
        let held = &self.game.held;
        for at in held.called().meshes(held.files.catalogue(), &held.index, model, object) {
            if !self.may_search() {
                return None;
            }
            let Ok(mesh) = self.at(at) else { continue };
            let fits = |held: &Object| {
                let fields = held.loaded.fields().ok()?;
                let mesh = Mesh::read(&fields).ok()??;
                fitted(&mesh, mesh.name, skeleton, model, object)
            };
            if let Some(joints) = fits(&mesh) {
                drawn.bones = joints;
                return Some(mesh);
            }
        }
        None
    }

    /// Finds what shows a mesh among the models with a name like its own.
    pub fn wearer(&mut self, shown: &Object) -> Option<Worn> {
        let fields = shown.loaded.fields().ok()?;
        let mesh = Mesh::read(&fields).ok()??;
        // Every level of detail is drawn alike.
        let nearest = level(mesh.name).map_or(mesh.name, |(rest, _)| rest);
        let held = &self.game.held;
        for at in held.called().models(held.files.catalogue(), &held.index, nearest) {
            let Ok(model) = self.at(at) else { continue };
            let Ok(nodes) = self.nodes(&model) else { continue };
            let Ok(all) = self.draws(&model.file, &nodes) else { continue };
            let bones: Vec<_> = nodes.into_iter().map(|node| node.bone).collect();
            let Some(skeleton) = skeleton(&bones) else { continue };
            for mut drawn in all {
                if let Some(to) = drawn.mesh {
                    if shown.at.is_some() && self.leads(&model.file, to) == shown.at {
                        return Some(worn(model.file, bones, drawn));
                    }
                    continue;
                }
                let Some(node) = drawn.node.and_then(|at| bones.get(at)) else { continue };
                let called = [mesh.name, nearest].into_iter().find(|name| before(name, &node.name).is_some());
                let Some(name) = called else { continue };
                if !self.may_search() {
                    return None;
                }
                if let Some(joints) = fitted(&mesh, name, &skeleton, &bones[0].name, &node.name) {
                    drawn.bones = joints;
                    return Some(worn(model.file, bones, drawn));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::before;

    #[test]
    fn a_mesh_is_called_like_an_object_if_its_name_ends_with_that_word_for_word() {
        assert_eq!(before("Separate_Hat_Model_Hat_Brim", "Hat_Brim"), Some("Separate_Hat_Model"));
        assert_eq!(before("Hat_Brim", "Hat_Brim"), Some(""));
        assert_eq!([before("Hat_Brim", "rim"), before("Hat_Brim_LOD1", "Hat_Brim"), before("Hat", "")], [None; 3]);
    }
}
