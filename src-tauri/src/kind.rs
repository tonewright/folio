// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a file is, as a person sorts them.

use crate::names::extension;
use serde::{Deserialize, Serialize};

/// What a file is. The interface names each in `src/files/kinds.js`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Texture,
    /// A mesh, or a model of several.
    Mesh,
    Animation,
    Material,
    Table,
    /// Any other asset.
    Package,
    Image,
    Text,
    Other,
}

const IMAGES: [(&str, &str); 7] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("gif", "image/gif"),
    ("ico", "image/x-icon"),
];
const TEXTS: [&str; 15] =
    ["json", "ini", "txt", "csv", "tsv", "xml", "lua", "js", "yaml", "yml", "toml", "md", "log", "uplugin", "uproject"];

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Texture,
        Kind::Mesh,
        Kind::Animation,
        Kind::Material,
        Kind::Table,
        Kind::Package,
        Kind::Image,
        Kind::Text,
        Kind::Other,
    ];

    /// The kind of a file that is no asset, by its extension.
    pub fn of_path(path: &str) -> Self {
        if image_type(path).is_some() {
            Self::Image
        } else if TEXTS.contains(&&*extension(path)) {
            Self::Text
        } else {
            Self::Other
        }
    }
}

/// Returns the media type of a picture that a browser can show, or `None` for any other file.
pub fn image_type(path: &str) -> Option<&'static str> {
    let extension = extension(path);
    IMAGES.iter().find(|(held, _)| *held == extension).map(|(_, kind)| *kind)
}
