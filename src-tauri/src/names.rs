// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a path says about its file.

/// Returns a path without its folders.
pub fn file_name(path: &str) -> &str {
    &path[path.rfind('/').map_or(0, |at| at + 1)..]
}

/// Returns the name of a file without its extension.
pub fn stem(path: &str) -> &str {
    let name = file_name(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Returns the extension in lower case, or an empty string.
pub fn extension(path: &str) -> String {
    file_name(path).rsplit_once('.').map_or(String::new(), |(_, extension)| extension.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_an_extension_of_its_own_and_not_that_of_its_folder() {
        assert_eq!(["a.b/C", "a/b.TXT", "a/b.c.D"].map(extension), ["", "txt", "d"]);
        assert_eq!(["a.b/C", "a/b.TXT", "a/b.c.D"].map(stem), ["C", "b", "b.c"]);
    }
}
