// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! How an animation moves a model.

use super::model::Bone;
use super::place::{inverse, product, whole, Pose};
use anyhow::{ensure, Result};
use std::collections::HashSet;

/// What a person is told of an animation that was not made for the model.
pub const UNFIT: &str = "This animation moves none of this model’s bones.";

/// Which skeleton a model or an animation was made for, as far as its file says.
#[derive(Debug, PartialEq, Eq)]
pub enum Rig {
    /// The engine's name for the skeleton.
    Named(String),
    /// The hash of each bone's path.
    Bones(HashSet<u32>),
}

/// How many in a hundred of an animation's bones a model has if it was made for that model. Animations often move a few
/// bones that only another costume of a character has.
const SHARED: usize = 90;

impl Rig {
    /// Whether an animation of this rig fits a model of the rig `model`.
    pub fn moves(&self, model: &Rig) -> bool {
        match (self, model) {
            (Self::Named(own), Self::Named(other)) => own.eq_ignore_ascii_case(other),
            (Self::Bones(own), Self::Bones(other)) => {
                !own.is_empty() && own.iter().filter(|bone| other.contains(bone)).count() * 100 >= own.len() * SHARED
            }
            _ => false,
        }
    }
}

/// Some samples of an animation, posed for a model.
pub struct Motion {
    /// How many samples a second it has, and how many in all.
    pub rate: f32,
    pub samples: usize,
    /// For each sample asked for, the pose of every bone of the model.
    pub poses: Vec<Vec<Pose>>,
}

impl Motion {
    /// Returns twelve numbers for each bone of each sample: the rows of the matrix that takes a vertex from where it rests
    /// to where it is then.
    pub fn matrices(&self, bones: &[Bone]) -> Result<Vec<f32>> {
        let rest = whole(bones, bones.iter().map(|bone| bone.pose))?;
        let rest: Vec<_> = rest.iter().map(inverse).collect();
        let mut held = Vec::with_capacity(self.poses.len() * bones.len() * 12);
        for poses in &self.poses {
            ensure!(poses.len() == bones.len(), UNFIT);
            for (now, rest) in whole(bones, poses.iter().copied())?.iter().zip(&rest) {
                held.extend(product(now, rest).as_flattened().iter().map(|&v| v as f32));
            }
        }
        Ok(held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_animation_fits_a_model_with_nearly_all_of_its_bones() {
        let bones = |held: std::ops::Range<u32>| Rig::Bones(held.collect());
        assert!(bones(0..20).moves(&bones(1..50)));
        assert!(!bones(0..20).moves(&bones(5..50)));
        assert!(!bones(0..0).moves(&bones(0..9)));
        assert!(Rig::Named("/Game/SK_A".into()).moves(&Rig::Named("/game/SK_a".into())));
    }

    #[test]
    fn a_bone_moves_with_its_parent_from_where_it_rests() {
        let at = |x| Pose { translation: [x, 0., 0.], ..Pose::NONE };
        let bone = |parent, pose| Bone { name: String::new(), parent, pose };
        let bones = [bone(None, at(1.)), bone(Some(0), at(2.))];
        let motion = Motion { rate: 30., samples: 1, poses: vec![vec![at(5.), at(2.)]] };
        let held = motion.matrices(&bones).unwrap();
        // Both have moved by 4, the child because its parent did.
        assert_eq!(held.chunks(12).map(|bone| bone[3]).collect::<Vec<_>>(), [4., 4.]);
    }
}
