// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Where bones are: their poses, and the matrices these make.

use super::model::Bone;
use anyhow::{Context, Result};

/// The place of a bone relative to its parent, in the engine's own axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// A quaternion `x, y, z, w`.
    pub rotation: [f32; 4],
    pub translation: [f32; 3],
    pub scale: [f32; 3],
}

#[cfg(test)]
impl Pose {
    pub const NONE: Self = Self { rotation: [0., 0., 0., 1.], translation: [0.; 3], scale: [1.; 3] };
}

/// The first three rows of a matrix. The last is always 0, 0, 0, 1.
pub type Matrix = [[f64; 4]; 3];

pub fn matrix(pose: &Pose) -> Matrix {
    let [x, y, z, w] = unit(pose.rotation);
    let turn = [
        [1. - 2. * (y * y + z * z), 2. * (x * y - z * w), 2. * (x * z + y * w)],
        [2. * (x * y + z * w), 1. - 2. * (x * x + z * z), 2. * (y * z - x * w)],
        [2. * (x * z - y * w), 2. * (y * z + x * w), 1. - 2. * (x * x + y * y)],
    ];
    let (scale, at) = (pose.scale.map(f64::from), pose.translation.map(f64::from));
    std::array::from_fn(|row| {
        let [a, b, c] = turn[row];
        [a * scale[0], b * scale[1], c * scale[2], at[row]]
    })
}

/// Returns a rotation as a quaternion of length 1.
pub fn unit(rotation: [f32; 4]) -> [f64; 4] {
    let held = rotation.map(f64::from);
    let length = held.iter().map(|v| v * v).sum::<f64>().sqrt();
    if length > 1e-12 {
        held.map(|v| v / length)
    } else {
        [0., 0., 0., 1.]
    }
}

/// Returns the rotation that turns by `b` and then by `a`.
pub fn turned(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let cell = |row: usize, column: usize| (0..3).map(|k| a[row][k] * b[k][column]).sum::<f64>();
    std::array::from_fn(|row| {
        std::array::from_fn(|column| cell(row, column) + if column == 3 { a[row][3] } else { 0. })
    })
}

/// Returns the matrix that undoes `m`, or one of zeros in place of its turn if `m` is flat.
pub fn inverse(m: &Matrix) -> Matrix {
    let cross = |a: usize, b: usize, c: usize, d: usize| m[a][c] * m[b][d] - m[a][d] * m[b][c];
    let cofactor = [
        [cross(1, 2, 1, 2), -cross(0, 2, 1, 2), cross(0, 1, 1, 2)],
        [-cross(1, 2, 0, 2), cross(0, 2, 0, 2), -cross(0, 1, 0, 2)],
        [cross(1, 2, 0, 1), -cross(0, 2, 0, 1), cross(0, 1, 0, 1)],
    ];
    let whole = (0..3).map(|k| m[0][k] * cofactor[k][0]).sum::<f64>();
    let share = if whole.abs() > 1e-30 { 1. / whole } else { 0. };
    let turn = cofactor.map(|row| row.map(|v| v * share));
    std::array::from_fn(|row| {
        let [a, b, c] = turn[row];
        [a, b, c, -(a * m[0][3] + b * m[1][3] + c * m[2][3])]
    })
}

/// Returns where a matrix takes a point.
pub fn moved(m: &Matrix, at: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = at.map(f64::from);
    m.map(|[a, b, c, d]| (a * x + b * y + c * z + d) as f32)
}

/// Returns the matrix of each of `bones` in the space of the model. `poses` has the pose of each.
pub fn whole(bones: &[Bone], poses: impl IntoIterator<Item = Pose>) -> Result<Vec<Matrix>> {
    let mut whole: Vec<Matrix> = Vec::with_capacity(bones.len());
    for (bone, pose) in bones.iter().zip(poses) {
        let own = matrix(&pose);
        whole.push(match bone.parent {
            Some(parent) => product(whole.get(parent).context(DAMAGED)?, &own),
            None => own,
        });
    }
    Ok(whole)
}

pub const DAMAGED: &str = "The skeleton of this model is damaged";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inverse_undoes_its_matrix() {
        let m = [[0., -2., 0., 5.], [3., 0., 0., -1.], [0., 0., 0.5, 2.]];
        let made = product(&inverse(&m), &m);
        for (row, held) in made.iter().enumerate() {
            for (column, v) in held.iter().enumerate() {
                assert!((v - f64::from(row == column)).abs() < 1e-12, "{made:?}");
            }
        }
    }

    #[test]
    fn two_turns_make_the_product_of_their_matrices() {
        let pose = |rotation| Pose { rotation, ..Pose::NONE };
        let (a, b) = ([0.5, 0.5, -0.5, 0.5], [0.6, 0., 0., 0.8]);
        let both = turned(unit(a), unit(b)).map(|v| v as f32);
        let (made, wanted) = (matrix(&pose(both)), product(&matrix(&pose(a)), &matrix(&pose(b))));
        assert!(made.as_flattened().iter().zip(wanted.as_flattened()).all(|(a, b)| (a - b).abs() < 1e-6));
    }
}
