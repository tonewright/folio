// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Turns an engine's axes into those of glTF, which measures in metres, with Y up, Z to the front and right-handed axes.
//!
//! A model has left-handed axes. Where Z is up, exchanging Y and Z turns them into glTF's, and where Y is, mirroring X does.
//! Either way the corners of a triangle keep their order: it is counterclockwise from its front before and after.

use crate::assets::model::{Axes, Bone, Up};
use crate::assets::place::{inverse, unit, whole, Matrix, Pose};
use anyhow::Result;

/// Returns a direction.
pub fn turned(axes: Axes, [x, y, z]: [f32; 3]) -> [f32; 3] {
    match axes.up {
        Up::Z => [x, z, y],
        Up::Y => [-x, y, z],
    }
}

/// Returns a place.
pub fn metres(axes: Axes, at: [f32; 3]) -> [f32; 3] {
    turned(axes, at).map(|v| v / axes.metre)
}

pub fn posed(axes: Axes, pose: &Pose) -> Pose {
    let [x, y, z, w] = unit(pose.rotation).map(|v| v as f32);
    let (rotation, scale) = match axes.up {
        Up::Z => ([-x, -z, -y, w], turned(axes, pose.scale)),
        Up::Y => ([x, -y, -z, w], pose.scale),
    };
    Pose { rotation, translation: metres(axes, pose.translation), scale }
}

/// Returns the matrix of each bone that takes a vertex from the mesh to the bone.
pub fn inverses(axes: Axes, bones: &[Bone]) -> Result<Vec<Matrix>> {
    Ok(whole(bones, bones.iter().map(|bone| posed(axes, &bone.pose)))?.iter().map(inverse).collect())
}

/// Returns a matrix column by column, with the row that it leaves out.
pub fn columns(m: &Matrix) -> [f32; 16] {
    std::array::from_fn(|at| match (at % 4, at / 4) {
        (3, 3) => 1.,
        (3, _) => 0.,
        (row, column) => m[row][column] as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::model::Front;
    use crate::assets::place::{matrix, moved};

    #[test]
    fn a_pose_moves_a_place_in_either_axes_alike() {
        let pose = Pose { rotation: [0.5, 0.1, -0.3, 0.8], translation: [3., 5., 7.], scale: [1., 2., 3.] };
        let at = [11., -13., 17.];
        for up in [Up::Z, Up::Y] {
            let axes = Axes { up, front: Front::Y, metre: 100., lowest_first: false };
            let made = moved(&matrix(&posed(axes, &pose)), metres(axes, at));
            let wanted = metres(axes, moved(&matrix(&pose), at));
            assert!(made.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-4), "{made:?} {wanted:?}");
        }
    }
}
