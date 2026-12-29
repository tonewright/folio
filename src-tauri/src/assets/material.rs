// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a material sets.

use super::Link;
use serde::Serialize;

/// What a material sets. A material instance of Unreal Engine states only what differs from its parent.
#[derive(Debug, Default, Serialize)]
pub struct Parameters {
    pub parent: Option<Link>,
    pub textures: Vec<Bound>,
    pub colours: Vec<Tint>,
    pub numbers: Vec<Amount>,
    pub switches: Vec<Choice>,
}

#[derive(Debug, Serialize)]
pub struct Bound {
    pub name: String,
    pub texture: Option<Link>,
}

#[derive(Debug, Serialize)]
pub struct Tint {
    pub name: String,
    /// In sRGB.
    pub colour: [u8; 4],
    /// Red, green, blue and alpha as the file states them, often above 1.
    pub stated: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Amount {
    pub name: String,
    /// As text, as JSON has no way to write every number.
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct Choice {
    pub name: String,
    pub on: bool,
}
