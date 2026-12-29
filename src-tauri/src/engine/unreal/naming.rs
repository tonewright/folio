// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The files that make up a package, and its kind.

use crate::catalogue::Naming;
use crate::kind::Kind;
use urtext_unreal::names::{package_stem, part_stem, PACKAGES, PARTS};
use urtext_unreal::{AnimSequence, DataTable, Export, Header, Material, SkeletalMesh, StaticMesh, Texture};

pub struct Packages;

impl Naming for Packages {
    fn is_asset(&self, path: &str) -> bool {
        package_stem(path).is_some()
    }

    fn kind(&self, path: &str) -> Option<Kind> {
        (!self.is_asset(path)).then(|| Kind::of_path(path))
    }

    fn stored(&self, path: &str) -> Vec<(&'static str, String)> {
        let parts = package_stem(path).into_iter().flat_map(|stem| PARTS.map(|part| (part, format!("{stem}{part}"))));
        std::iter::once(("", path.to_owned())).chain(parts).collect()
    }

    fn wholes(&self, path: &str) -> Vec<String> {
        part_stem(path).into_iter().flat_map(|stem| PACKAGES.map(|package| format!("{stem}{package}"))).collect()
    }

    /// A level can have the name of another package.
    fn converted(&self, path: &str, extension: &str) -> Option<String> {
        let level = path.to_ascii_lowercase().ends_with(".umap");
        package_stem(path).filter(|_| !level).map(|stem| format!("{stem}.{extension}"))
    }
}

/// The kind of a package by the classes of its objects. The first that fits is what a person opens the package for.
pub fn kind(header: &Header) -> Kind {
    main(header).map_or(Kind::Package, |(kind, _)| kind)
}

/// The object of a package that gives it its kind, unless that is [`Kind::Package`].
pub fn main<'h>(header: &'h Header) -> Option<(Kind, &'h Export)> {
    [
        (Kind::Texture, Texture::CLASSES),
        (Kind::Mesh, SkeletalMesh::CLASSES),
        (Kind::Mesh, StaticMesh::CLASSES),
        (Kind::Animation, AnimSequence::CLASSES),
        (Kind::Material, Material::CLASSES),
        (Kind::Table, DataTable::CLASSES),
    ]
    .into_iter()
    .find_map(|(kind, classes)| header.exported(classes).map(|export| (kind, export)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_is_stored_with_its_parts_and_any_other_file_alone() {
        let parts = Packages.stored("a/T.uasset");
        assert_eq!(parts.iter().map(|(part, _)| *part).collect::<Vec<_>>()[..3], ["", ".uexp", ".ubulk"]);
        assert_eq!(Packages.stored("a/b.txt"), [("", "a/b.txt".to_owned())]);
        assert_eq!(Packages.wholes("a/T.ubulk"), ["a/T.uasset", "a/T.umap"]);
    }
}
