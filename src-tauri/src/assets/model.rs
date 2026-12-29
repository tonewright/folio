// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A mesh as vertices and triangles, with the bones that move it.

use super::place::Pose;
use crate::fault::Fault;
use anyhow::{ensure, Result};
use std::ops::Range;

pub const VERTICES: usize = 3_000_000;
pub const INDICES: usize = 12_000_000;
/// The most sets of texture coordinates that are read.
pub const COORDINATES: usize = 4;
/// The cause for a model whose triangles or parts name vertices that it lacks.
pub const TOO_FEW: &str = "there are too few vertices";

/// Which way up a model stands. Its axes are left-handed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Up {
    Y,
    Z,
}

/// The axis that a model looks along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    X,
    Y,
    Z,
}

/// What the numbers of a model mean.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    pub up: Up,
    pub front: Front,
    /// How many of its units make a metre.
    pub metre: f32,
    /// Whether texture coordinates count from the lowest row of a picture.
    pub lowest_first: bool,
}

pub struct Slot {
    pub name: String,
    /// The name that the engine has for its material.
    pub material: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    /// The place of its parent in the list, which comes before it.
    pub parent: Option<usize>,
    /// Where it rests, relative to its parent.
    pub pose: Pose,
}

/// The bones that move each vertex with their weights, heaviest first.
#[derive(Default)]
pub struct Influences {
    /// Where those of each vertex end in `held`.
    ends: Vec<usize>,
    held: Vec<(u16, u16)>,
}

impl Influences {
    /// Adds the next vertex, which `held` move.
    pub fn push(&mut self, held: impl Iterator<Item = (u16, u16)>) {
        let from = self.held.len();
        self.held.extend(held);
        self.held[from..].sort_by_key(|&(_, weight)| std::cmp::Reverse(weight));
        self.ends.push(self.held.len());
    }

    /// The number of vertices.
    pub fn len(&self) -> usize {
        self.ends.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &[(u16, u16)]> {
        let from = std::iter::once(0).chain(self.ends.iter().copied());
        from.zip(&self.ends).map(|(from, &end)| &self.held[from..end])
    }
}

pub struct Model {
    pub axes: Axes,
    /// The material slots, by which `parts` names its materials.
    pub slots: Vec<Slot>,
    /// The bones, parents before children. Empty if none moves the mesh.
    pub bones: Vec<Bone>,
    /// Where each vertex is while every bone rests.
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Each set of texture coordinates, with one for each vertex.
    pub coordinates: Vec<Vec<[f32; 2]>>,
    /// What moves each vertex, or empty if there are no bones.
    pub influences: Influences,
    /// The corners of the triangles, counterclockwise as seen from their front, as Unreal Engine has them.
    pub indices: Vec<u32>,
    /// The material slot of each section, and its place in `indices`.
    pub parts: Vec<(u16, Range<usize>)>,
}

/// Returns a texture coordinate, or zeros for one that is not there or lies nowhere.
pub fn coordinate(held: Option<[f32; 2]>) -> [f32; 2] {
    held.filter(|uv| uv.iter().all(|v| v.is_finite())).unwrap_or_default()
}

impl Model {
    pub fn new(axes: Axes) -> Self {
        Self {
            axes,
            slots: Vec::new(),
            bones: Vec::new(),
            positions: Vec::new(),
            normals: Vec::new(),
            coordinates: Vec::new(),
            influences: Influences::default(),
            indices: Vec::new(),
            parts: Vec::new(),
        }
    }

    /// Adds a vertex. `at` must be a place.
    pub fn vertex(&mut self, at: [f32; 3], normal: [f32; 3]) -> Result<()> {
        ensure!(self.positions.len() < VERTICES, Fault::LargeModel);
        ensure!(at.iter().all(|v| v.is_finite()), Fault::DamagedModel.because("a vertex lies nowhere"));
        self.positions.push(at);
        self.normals.push(normal);
        Ok(())
    }

    /// Adds the triangles of a section, whose corners are vertices from `first` up to the last one added.
    pub fn part(&mut self, slot: u16, first: usize, corners: impl Iterator<Item = u32>) -> Result<()> {
        let from = self.indices.len();
        for corner in corners {
            let vertex = first + corner as usize;
            let fits = vertex < self.positions.len() && self.indices.len() < INDICES;
            ensure!(fits, Fault::DamagedModel.because("a triangle has no such corner, or there are too many"));
            self.indices.push(vertex as u32);
        }
        // A file may state part of a triangle.
        self.indices.truncate(from + (self.indices.len() - from) / 3 * 3);
        if self.indices.len() > from {
            self.parts.push((slot, from..self.indices.len()));
        }
        Ok(())
    }
}
