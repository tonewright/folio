// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a path says about its file.

/// The files a package is stored in beside its header, in the order a person would look at them.
pub const PARTS: [&str; 4] = [".uexp", ".ubulk", ".uptnl", ".m.ubulk"];
pub const PACKAGES: [&str; 2] = [".uasset", ".umap"];

fn without<'a>(path: &'a str, end: &str) -> Option<&'a str> {
    let (stem, tail) = path.split_at_checked(path.len().checked_sub(end.len())?)?;
    tail.eq_ignore_ascii_case(end).then_some(stem)
}

/// Returns the path of a package without its extension, or `None` for any other file.
pub fn package_stem(path: &str) -> Option<&str> {
    PACKAGES.iter().find_map(|end| without(path, end))
}

/// Returns the path of one of a package's [`PARTS`] without its extension, or `None` for any other file.
pub fn part_stem(path: &str) -> Option<&str> {
    PARTS.iter().rev().find_map(|end| without(path, end))
}

pub fn is_package(path: &str) -> bool {
    package_stem(path).is_some()
}

/// Returns the extension in lower case, or an empty string.
pub fn extension(path: &str) -> String {
    let name = &path[path.rfind('/').map_or(0, |at| at + 1)..];
    name.rsplit_once('.').map_or(String::new(), |(_, extension)| extension.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_and_its_parts_share_a_stem() {
        for (path, package, part) in [
            ("a/T_1.uasset", Some("a/T_1"), None),
            ("a/L.UMAP", Some("a/L"), None),
            ("a/T_1.uexp", None, Some("a/T_1")),
            ("a/T_1.m.ubulk", None, Some("a/T_1")),
            ("a/T.b.UBULK", None, Some("a/T.b")),
            ("a/Élan.ini", None, None),
            ("é", None, None),
        ] {
            assert_eq!((package_stem(path), part_stem(path)), (package, part), "{path}");
        }
        assert_eq!(["a.b/C", "a/b.TXT"].map(extension), ["", "txt"]);
    }
}
