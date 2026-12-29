// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Plays animations on a model. An animation knows the objects it moves by the hash of the path that leads to each.

use super::classes::{CLIP, GAME_OBJECT, MESH};
use super::hand::Hand;
use super::scene::ours;
use crate::assets::model::Bone;
use crate::assets::motion::{Motion, Rig, UNFIT};
use crate::assets::place::Pose;
use anyhow::{ensure, Context, Result};
use crc32fast::Hasher;
use std::collections::HashSet;
use std::ops::Range;
use urtext_unity::animation::{At, Moves, Player};
use urtext_unity::{assets, AnimationClip, Skeleton};

/// The samples a second that a clip which does not say is shown at.
const RATE: f32 = 30.;
/// The most samples of a clip.
const LONGEST: f32 = 1e7;

/// Whether a track moves an object, and not a property of one.
fn is_moving(moves: &Moves) -> bool {
    matches!(moves, Moves::Rotation | Moves::Translation | Moves::Scale | Moves::Euler(_))
}

/// The most hashes that the bones of one model are known by.
const HASHES: usize = 1_000_000;

/// Returns the hash of the path to each bone from every one that it lies in, as any of them may be the animated object.
fn paths(bones: &[Bone]) -> Result<HashSet<u32>> {
    let (mut whole, mut count) = (Vec::<Vec<u32>>::with_capacity(bones.len()), 0);
    for bone in bones {
        let further = |&hash: &u32| {
            let mut path = Hasher::new_with_initial(hash);
            path.update(b"/");
            path.update(bone.name.as_bytes());
            path.finalize()
        };
        let above = bone.parent.and_then(|parent| whole.get(parent));
        let mut held: Vec<_> = above.into_iter().flatten().map(further).collect();
        held.push(crc32fast::hash(bone.name.as_bytes()));
        count += held.len();
        ensure!(count <= HASHES, "This model has too many objects.");
        whole.push(held);
    }
    Ok(whole.into_iter().flatten().collect())
}

impl Hand<'_> {
    pub fn rig_of(&mut self, path: &str) -> Result<Option<Rig>> {
        let class = self.game.asset(path).map(|asset| asset.class);
        if class == Some(CLIP) {
            let object = self.object(path)?;
            let fields = object.loaded.fields()?;
            let clip = AnimationClip::read(&fields)?.context(NOT_ONE)?;
            let moved = clip.tracks.iter().filter(|track| track.path != 0 && is_moving(&track.moves));
            return Ok(Some(Rig::Bones(moved.map(|track| track.path).collect())));
        }
        if ![Some(GAME_OBJECT), Some(MESH)].contains(&class) {
            return Ok(None);
        }
        let bones = self.joints(path)?;
        Ok(if bones.is_empty() { None } else { Some(Rig::Bones(paths(&bones)?)) })
    }

    /// Poses `bones` by some samples of the clip at `path`.
    pub fn play(&mut self, path: &str, bones: &[Bone], samples: Range<usize>) -> Result<Motion> {
        let object = self.object(path)?;
        let fields = object.loaded.fields()?;
        let clip = AnimationClip::read(&fields)?.context(NOT_ONE)?;
        let mut skeleton = Skeleton::default();
        for bone in bones {
            let pose = assets::Pose {
                rotation: bone.pose.rotation,
                translation: bone.pose.translation,
                scale: bone.pose.scale,
            };
            let parent = bone.parent.map(|parent| parent as u32);
            skeleton.add(bone.name.clone(), parent, pose).context(UNFIT)?;
        }
        let joints = skeleton.joints_of(&clip.tracks.iter().map(|track| track.path).collect::<Vec<_>>());
        let moves = clip.tracks.iter().zip(&joints).any(|(track, joint)| joint.is_some() && is_moving(&track.moves));
        ensure!(moves, UNFIT);

        let mut bytes = Vec::new();
        let packed = clip.clip(self.fetched(&object.file, &clip.data, &mut bytes)?)?;
        let rate = if clip.sample_rate > 0. { clip.sample_rate } else { RATE };
        let length = (clip.stop - clip.start) * rate;
        ensure!(length < LONGEST, "This animation is too long.");
        let whole = length.round().max(0.) as usize + 1;
        let rest: Vec<_> = skeleton.joints().iter().map(|joint| joint.pose).collect();
        let mut player = Player::default();
        let poses = (samples.start..samples.end.min(whole)).map(|at| {
            let mut pose = rest.clone();
            let second = (clip.start + at as f32 / rate).min(clip.stop);
            player.pose(&packed, At::Seconds(second), &joints, &mut pose);
            pose.iter().map(ours).collect::<Vec<Pose>>()
        });
        Ok(Motion { poses: poses.collect(), rate, samples: whole })
    }
}

const NOT_ONE: &str = "This file is not an animation.";
