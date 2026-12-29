// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The buffers of a mesh, byte for byte as a game hands them to the graphics card.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Holds {
    Index,
    /// The place of each vertex, with whatever else lies in the same buffer.
    Position,
    /// Its texture coordinates and its colour.
    Texcoord,
    /// The bones that move it.
    Blend,
}

/// The buffers of one mesh, that of its indices first and then those of its vertices by their slots.
pub struct Buffers {
    pub name: String,
    /// Whether the game moves its vertices, by bones or by blend shapes.
    pub moved: bool,
    pub all: Vec<(Holds, Vec<u8>)>,
}
