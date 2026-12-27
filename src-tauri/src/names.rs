// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a path says about its file.

use urtext_unreal::names::{package_stem, PARTS};

/// Returns each file that `path` is stored in with its path: the file itself under an empty name, then for a package each of
/// its [`PARTS`], which it need not have.
pub fn stored(path: &str) -> impl Iterator<Item = (&'static str, String)> + '_ {
    let parts = package_stem(path).into_iter().flat_map(|stem| PARTS.map(|part| (part, format!("{stem}{part}"))));
    std::iter::once(("", path.to_owned())).chain(parts)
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
    fn a_package_is_stored_with_its_parts_and_any_other_file_alone() {
        assert_eq!(["a.b/C", "a/b.TXT"].map(extension), ["", "txt"]);
        assert_eq!(stored("a/T.uasset").map(|(part, _)| part).collect::<Vec<_>>()[..3], ["", ".uexp", ".ubulk"]);
        assert_eq!(stored("a/b.txt").collect::<Vec<_>>(), [("", "a/b.txt".to_owned())]);
    }
}
