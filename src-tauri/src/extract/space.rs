// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Turns the engine's space into that of glTF.
//!
//! Unreal Engine measures in centimetres, with Z up and left-handed axes. glTF measures in metres, with Y up and
//! right-handed ones. Exchanging Y and Z turns one into the other. The corners of a triangle keep their order, which is
//! counterclockwise from its front in both.

use anyhow::{Context, Result};
use urtext_unreal::assets::{Bone, Pose};

/// The engine's units in a metre.
const METRE: f32 = 100.;

/// The first three rows of a matrix. The last is always 0, 0, 0, 1.
type Matrix = [[f64; 4]; 3];

pub fn turned([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, z, y]
}

pub fn metres(at: [f32; 3]) -> [f32; 3] {
    turned(at).map(|v| v / METRE)
}

/// Returns the rotation of a pose as a quaternion of length 1.
pub fn rotation(pose: &Pose) -> [f64; 4] {
    let [x, y, z, w] = pose.rotation.map(f64::from);
    let length = (x * x + y * y + z * z + w * w).sqrt().max(1e-12);
    [-x / length, -z / length, -y / length, w / length]
}

/// Returns the matrix of each bone that takes a vertex from the mesh to the bone.
pub fn inverses(bones: &[Bone]) -> Result<Vec<Matrix>> {
    let mut whole: Vec<Matrix> = Vec::with_capacity(bones.len());
    for bone in bones {
        let own = matrix(&bone.pose);
        whole.push(match bone.parent {
            Some(parent) => {
                product(whole.get(usize::from(parent)).context("The skeleton of this model is damaged")?, &own)
            }
            None => own,
        });
    }
    Ok(whole.iter().map(inverse).collect())
}

fn matrix(pose: &Pose) -> Matrix {
    let [x, y, z, w] = rotation(pose);
    let turn = [
        [1. - 2. * (y * y + z * z), 2. * (x * y - z * w), 2. * (x * z + y * w)],
        [2. * (x * y + z * w), 1. - 2. * (x * x + z * z), 2. * (y * z - x * w)],
        [2. * (x * z - y * w), 2. * (y * z + x * w), 1. - 2. * (x * x + y * y)],
    ];
    let (scale, at) = (turned(pose.scale).map(f64::from), metres(pose.translation).map(f64::from));
    std::array::from_fn(|row| {
        let [a, b, c] = turn[row];
        [a * scale[0], b * scale[1], c * scale[2], at[row]]
    })
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let cell = |row: usize, column: usize| (0..3).map(|k| a[row][k] * b[k][column]).sum::<f64>();
    std::array::from_fn(|row| {
        std::array::from_fn(|column| cell(row, column) + if column == 3 { a[row][3] } else { 0. })
    })
}

fn inverse(m: &Matrix) -> Matrix {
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
}
