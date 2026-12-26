// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a file is, as a person sorts them.

use crate::catalogue::extension;
use serde::{Deserialize, Serialize};
use urtext_unreal::{DataTable, Export, Header, Material, SkeletalMesh, StaticMesh, Texture};

/// What a file is. The interface names each in `src/browse/kinds.js`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Texture,
    Mesh,
    Material,
    Table,
    /// Any other package.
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
    pub const ALL: [Kind; 8] =
        [Kind::Texture, Kind::Mesh, Kind::Material, Kind::Table, Kind::Package, Kind::Image, Kind::Text, Kind::Other];

    /// The kind of a package by the classes of its objects. The first that fits is what a person opens the package for.
    pub fn of_package(header: &Header) -> Self {
        Self::asset(header).map_or(Self::Package, |(kind, _)| kind)
    }

    /// The object of a package that gives it its kind, unless that is [`Kind::Package`].
    pub fn asset<'h>(header: &'h Header) -> Option<(Self, &'h Export)> {
        [
            (Self::Texture, Texture::CLASSES),
            (Self::Mesh, SkeletalMesh::CLASSES),
            (Self::Mesh, StaticMesh::CLASSES),
            (Self::Material, Material::CLASSES),
            (Self::Table, DataTable::CLASSES),
        ]
        .into_iter()
        .find_map(|(kind, classes)| header.exported(classes).map(|export| (kind, export)))
    }

    /// The kind of a file that is not a package, by its extension.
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
