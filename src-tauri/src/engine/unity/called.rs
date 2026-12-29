// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Finds the meshes and the models of a game by what they are called, as a game that keeps the two apart names them alike.

use super::classes::{GAME_OBJECT, MESH};
use super::index::At;
use std::cmp::Reverse;
use std::collections::HashMap;
use urtext_unity::Catalogue;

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
    /// The models that have a word in their name.
    models: HashMap<Box<str>, Vec<At>>,
}

fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split('_').filter(|word| !word.is_empty()).take(WORDS)
}

/// Returns how many words of `name` are in `other` too.
fn shared(name: &str, other: &str) -> usize {
    words(name).filter(|&word| words(other).any(|held| held == word)).count()
}

/// Whether the whole of `part` is in `name`, word for word.
pub fn has(name: &str, part: &str) -> bool {
    !part.is_empty() && format!("_{name}_").contains(&format!("_{part}_"))
}

/// Returns what comes before `object` in the name of a mesh that is called like it, such as the name of its model.
pub fn before<'n>(mesh: &'n str, object: &str) -> Option<&'n str> {
    let rest = mesh.strip_suffix(object).filter(|_| !object.is_empty())?;
    if rest.is_empty() {
        Some(rest)
    } else {
        rest.strip_suffix('_')
    }
}

/// Returns some assets by their rank, then by the length of their names.
fn sorted<T: Ord>(ranked: impl Iterator<Item = (T, usize, At)>) -> Vec<At> {
    let mut ranked: Vec<_> = ranked.collect();
    ranked.sort_unstable();
    ranked.into_iter().map(|(.., at)| at).collect()
}

impl Called {
    pub fn new(catalogue: &Catalogue) -> Self {
        let (mut meshes, mut models) = (Vec::new(), HashMap::<Box<str>, Vec<_>>::new());
        for (asset, at) in catalogue.assets().zip(0..) {
            match asset.class {
                MESH => meshes.push((asset.name, at)),
                GAME_OBJECT => {
                    for word in words(asset.name) {
                        match models.get_mut(word) {
                            // A name can have a word twice.
                            Some(held) if held.last() == Some(&at) => {}
                            Some(held) => held.push(at),
                            None => _ = models.insert(word.into(), vec![at]),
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
    pub fn meshes(&self, catalogue: &Catalogue, model: &str, object: &str) -> Vec<At> {
        let name = |at: At| catalogue.asset(at as usize).map_or("", |asset| asset.name);
        let from = self.meshes.partition_point(|&at| name(at).bytes().rev().lt(object.bytes().rev()));
        let ends = self.meshes[from..].iter().take_while(|&&at| name(at).ends_with(object));
        sorted(ends.filter_map(|&at| {
            let rest = before(name(at), object)?;
            Some((Reverse((has(rest, model), rest.is_empty(), shared(rest, model))), rest.len(), at))
        }))
    }

    /// Returns the models with a name like that of `mesh`: those first that have their whole name in it, then those that share
    /// the rarest words with it, then those that share the most.
    pub fn models(&self, catalogue: &Catalogue, mesh: &str) -> Vec<At> {
        let mut found = HashMap::<At, f64>::new();
        for with in words(mesh).filter_map(|word| self.models.get(word)).filter(|with| with.len() <= COMMON) {
            with.iter().for_each(|&at| *found.entry(at).or_default() += 1. / with.len() as f64);
        }
        sorted(found.into_iter().filter_map(|(at, rarity)| {
            let name = catalogue.asset(at as usize)?.name;
            let whole = if has(mesh, name) { name.len() } else { 0 };
            Some((Reverse((whole, (rarity * SCALE) as u64, shared(name, mesh))), name.len(), at))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{before, has};

    #[test]
    fn a_mesh_is_called_like_an_object_if_its_name_ends_with_that_word_for_word() {
        assert_eq!(before("Separate_Hat_Model_Hat_Brim", "Hat_Brim"), Some("Separate_Hat_Model"));
        assert_eq!(before("Hat_Brim", "Hat_Brim"), Some(""));
        assert_eq!([before("Hat_Brim", "rim"), before("Hat_Brim_LOD1", "Hat_Brim"), before("Hat", "")], [None; 3]);
        assert!(has("Separate_Hat_Model", "Hat") && !has("Separate_Hats", "Hat") && !has("Hat", ""));
    }
}
