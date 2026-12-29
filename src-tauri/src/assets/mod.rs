// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What an asset is, whichever engine it was made for. An [engine](crate::engine) reads these, and the views and the
//! extraction are made from them.

pub mod buffers;
pub mod document;
pub mod json;
pub mod look;
pub mod material;
pub mod model;
pub mod motion;
pub mod place;
pub mod texture;

use serde::Serialize;

/// Something that a file refers to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Link {
    /// The name that the engine has for it.
    pub name: String,
    /// The path of the file that holds it, if the game has one.
    pub path: Option<String>,
}

/// An object that a file uses.
#[derive(Debug, Serialize)]
pub struct Import {
    pub class: Option<String>,
    #[serde(flatten)]
    pub link: Link,
}
