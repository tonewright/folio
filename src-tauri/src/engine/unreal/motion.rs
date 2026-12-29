// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Plays the animations of a package on a model.

use super::hand::Hand;
use crate::assets::model::Bone;
use crate::assets::motion::{Motion, Rig, UNFIT};
use crate::assets::place::{turned, unit, Pose};
use anyhow::{ensure, Context, Result};
use std::collections::HashMap;
use std::ops::Range;
use urtext_unreal::animation::{Additive, At, Player};
use urtext_unreal::names::enumerated;
use urtext_unreal::{assets, find_value, AnimSequence, Object, Reference, Skeleton, Value};

/// How the engine places a bone of a model that has other proportions than the skeleton.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placed {
    /// As the animation says.
    Animation,
    /// Where the model has it. The animation only turns it.
    Model,
    /// As the animation says, made longer or shorter by as much as the model's bone is.
    Scaled,
}

/// A skeleton, with how each of its bones is placed.
struct Bones {
    held: Vec<assets::Bone>,
    placed: Vec<Placed>,
}

pub fn ours(pose: &assets::Pose) -> Pose {
    Pose { rotation: pose.rotation, translation: pose.translation, scale: pose.scale }
}

fn package(reference: &Reference) -> Option<String> {
    match reference {
        Reference::Imported { package, .. } => Some(package.to_string()),
        _ => None,
    }
}

impl Hand<'_> {
    /// Returns the skeleton that a mesh or an animation names, by what its package imports.
    pub fn rig_of(&mut self, path: &str) -> Result<Option<Rig>> {
        self.opened(path, |opened| {
            opened.link()?;
            let skeleton = |import: &Reference| match import {
                Reference::Imported { class: Some(class), .. } => &**class == "Skeleton",
                _ => false,
            };
            Ok(opened.header().imports().find(skeleton).as_ref().and_then(package).map(Rig::Named))
        })
    }

    /// Poses the bones of a `model` by some samples of the animation at `path`.
    pub fn play(&mut self, path: &str, model: &[Bone], samples: Range<usize>) -> Result<Motion> {
        let named = |sequence: &AnimSequence| sequence.skeleton.as_ref().and_then(package);
        let name = self.loaded(path, |loaded| Ok(named(&sequence(loaded.package.find(AnimSequence::read)?)?)))?;
        let missing = "The skeleton of this animation is not in the open archives.";
        let skeleton = name.and_then(|name| self.names().link(&name).path).context(missing)?;
        let bones = self.of_game(&skeleton, |loaded| {
            let held = loaded.package.find(|object| Ok(Skeleton::read(object)?.map(|held| (held, object))))?;
            let (held, object) = held.context(missing)?;
            Ok(Bones { placed: placed(object, held.bones.len()), held: held.bones })
        })?;
        self.loaded(path, |loaded| {
            let sequence = sequence(loaded.package.find(AnimSequence::read)?)?;
            let clip = loaded.streams.clip(&sequence)?.context("This animation is not installed.")?;
            let fit = Fit::new(&bones, model, &sequence)?;
            let rest: Vec<_> = match sequence.additive {
                None => bones.held.iter().map(|bone| bone.pose).collect(),
                Some(_) => vec![nothing(&bones); bones.held.len()],
            };
            let mut player = Player::default();
            let shown = samples.start..samples.end.min(clip.samples());
            let poses = shown.map(|at| {
                let mut pose = rest.clone();
                player.pose(&clip, At::Sample(at), &mut pose);
                fit.posed(&pose, sequence.additive)
            });
            Ok(Motion { poses: poses.collect(), rate: clip.sample_rate(), samples: clip.samples() })
        })
    }
}

fn sequence(held: Option<AnimSequence>) -> Result<AnimSequence> {
    held.context("This file is not an animation.")
}

/// Returns the pose that adds nothing to another.
fn nothing(bones: &Bones) -> assets::Pose {
    let mut pose = bones.held.first().map(|bone| bone.pose).expect("a skeleton that an animation moves has bones");
    (pose.rotation, pose.translation, pose.scale) = ([0., 0., 0., 1.], [0.; 3], [0.; 3]);
    pose
}

/// Reads how each bone of a skeleton is placed. One that does not say follows the animation.
fn placed(skeleton: Object, count: usize) -> Vec<Placed> {
    let held = skeleton.properties().unwrap_or_default();
    let mut placed = vec![Placed::Animation; count];
    if let Some(Value::Array(tree)) = find_value(&held, &["BoneTree"]) {
        for (placed, bone) in placed.iter_mut().zip(tree) {
            let Value::Struct(bone) = bone else { continue };
            let Some(Value::Name(mode)) = find_value(bone, &["TranslationRetargetingMode"]) else { continue };
            *placed = match enumerated(mode) {
                "Skeleton" => Placed::Model,
                "AnimationScaled" | "OrientAndScale" => Placed::Scaled,
                _ => Placed::Animation,
            };
        }
    }
    placed
}

/// How the bones of a skeleton and those of a model belong together.
struct Fit<'a> {
    model: &'a [Bone],
    /// For each bone of the model, its place in the skeleton, and how its translation there becomes that of the model.
    from: Vec<Option<(usize, Placed, f32)>>,
}

impl<'a> Fit<'a> {
    fn new(bones: &Bones, model: &'a [Bone], sequence: &AnimSequence) -> Result<Self> {
        let places: HashMap<String, usize> =
            bones.held.iter().enumerate().map(|(at, bone)| (bone.name.to_ascii_lowercase(), at)).collect();
        let from: Vec<_> = model
            .iter()
            .map(|bone| {
                let &at = places.get(&bone.name.to_ascii_lowercase())?;
                let length = |of: [f32; 3]| of.iter().map(|v| v * v).sum::<f32>().sqrt();
                let (own, other) = (length(bone.pose.translation), length(bones.held[at].pose.translation));
                Some((at, bones.placed[at], if other > 1e-4 { own / other } else { 1. }))
            })
            .collect();
        let moves = |&(at, ..): &(usize, Placed, f32)| sequence.bones.contains(&(at as u16));
        ensure!(from.iter().flatten().any(moves), UNFIT);
        Ok(Self { model, from })
    }

    /// Returns the pose of each bone of the model from that of each bone of the skeleton.
    fn posed(&self, held: &[assets::Pose], additive: Option<Additive>) -> Vec<Pose> {
        let of = self.model.iter().zip(&self.from);
        let Some(additive) = additive else {
            return of
                .map(|(bone, from)| {
                    let Some((at, placed, share)) = *from else { return bone.pose };
                    let pose = ours(&held[at]);
                    let translation = match placed {
                        Placed::Animation => pose.translation,
                        Placed::Model => bone.pose.translation,
                        Placed::Scaled => pose.translation.map(|v| v * share),
                    };
                    Pose { translation, ..pose }
                })
                .collect();
        };
        // The turn of each bone in the space of the whole mesh, before and after.
        let mut turns: Vec<([f64; 4], [f64; 4])> = Vec::with_capacity(self.model.len());
        of.map(|(bone, from)| {
            let mut pose = bone.pose;
            let above = bone
                .parent
                .and_then(|parent| turns.get(parent).copied())
                .unwrap_or(([0., 0., 0., 1.], [0., 0., 0., 1.]));
            let own = unit(pose.rotation);
            let whole = turned(above.0, own);
            let mut now = own;
            if let Some((at, ..)) = *from {
                let added = &held[at];
                pose.translation = std::array::from_fn(|axis| pose.translation[axis] + added.translation[axis]);
                pose.scale = std::array::from_fn(|axis| pose.scale[axis] * (1. + added.scale[axis]));
                now = match additive {
                    Additive::Local => turned(unit(added.rotation), own),
                    _ => {
                        let [x, y, z, w] = above.1;
                        turned([-x, -y, -z, w], turned(unit(added.rotation), whole))
                    }
                };
            }
            pose.rotation = now.map(|v| v as f32);
            turns.push((whole, turned(above.1, now)));
            pose
        })
        .collect()
    }
}
