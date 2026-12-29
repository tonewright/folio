// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The files of a plugin: a folder, or the same packed as a `.folioplugin` file, which is a zip archive.

use super::manifest::Manifest;
use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

/// The most bytes that the files of a plugin have together, packed or not.
const MOST: u64 = 32 << 20;
/// The most files of a plugin, and the most names in the path of one.
const FILES: usize = 200;
const DEPTH: usize = 8;

const MANIFEST: &str = "plugin.json";
/// The script that is run.
pub const SCRIPT: &str = "main.js";

const NOT_ONE: &str = "This file is not a Folio plugin.";
const NAMED: &str = "This plugin has a file with an unsupported name";
const TOO_LARGE: &str = "This plugin is too large.";

pub struct Package {
    pub manifest: Manifest,
    /// Each file by its path, with `/` between folders.
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Whether every system can have a file at `path`, and only below the folder that it is written to.
fn is_plain(path: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_. ".contains(c);
    let device = |part: &str| {
        let stem = part.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
        let numbered = |name: &str| stem.strip_prefix(name).is_some_and(|rest| rest.len() == 1);
        ["CON", "PRN", "AUX", "NUL"].contains(&&*stem) || numbered("COM") || numbered("LPT")
    };
    let part = |part: &str| {
        !part.is_empty() && part.len() <= 80 && part.chars().all(plain) && !part.ends_with(['.', ' ']) && !device(part)
    };
    path.split('/').count() <= DEPTH && path.split('/').all(part)
}

/// Collects files, and holds them to the limits.
#[derive(Default)]
struct Files {
    held: BTreeMap<String, Vec<u8>>,
    /// Every folder and file, by its path in lower case.
    spelt: BTreeMap<String, String>,
    size: u64,
}

impl Files {
    /// Adds a file, but for a hidden one, as tools leave those behind.
    fn add(&mut self, path: String, file: impl Read) -> Result<()> {
        if path.split('/').any(|part| part.starts_with('.') && part != "." && part != "..") {
            return Ok(());
        }
        ensure!(is_plain(&path), "{NAMED}: {path}");
        ensure!(self.held.len() < FILES, TOO_LARGE);
        let mut bytes = Vec::new();
        file.take(MOST - self.size + 1).read_to_end(&mut bytes).context(NOT_ONE)?;
        self.size += bytes.len() as u64;
        ensure!(self.size <= MOST, TOO_LARGE);
        ensure!(!self.held.contains_key(&path), "{NAMED}: {path}");
        // Windows would put two folders whose names differ only in case together.
        for (end, _) in path.match_indices('/').chain([(path.len(), "")]) {
            let spelt = self.spelt.entry(path[..end].to_ascii_lowercase()).or_insert_with(|| path[..end].into());
            ensure!(*spelt == path[..end], "{NAMED}: {path}");
        }
        self.held.insert(path, bytes);
        Ok(())
    }

    fn add_folder(&mut self, folder: &Path, within: &str) -> Result<()> {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let (path, kind) = (format!("{within}{name}"), entry.file_type()?);
            // A link could lead out of the folder.
            ensure!(!kind.is_symlink(), "{NAMED}: {path}");
            if name.starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                ensure!(is_plain(&path), "{NAMED}: {path}");
                self.add_folder(&entry.path(), &format!("{path}/"))?;
            } else {
                self.add(path, File::open(entry.path())?)?;
            }
        }
        Ok(())
    }

    fn package(self) -> Result<Package> {
        let manifest = Manifest::read(self.held.get(MANIFEST).context(NOT_ONE)?)?;
        ensure!(self.held.contains_key(SCRIPT), "This plugin has no main.js.");
        Ok(Package { manifest, files: self.held })
    }
}

impl Package {
    /// Reads the packed plugin at `path`.
    pub fn packed(path: &Path) -> Result<Self> {
        let file = File::open(path).context("Could not read the plugin")?;
        ensure!(file.metadata()?.len() <= MOST, TOO_LARGE);
        let mut archive = zip::ZipArchive::new(file).ok().context(NOT_ONE)?;
        let names: Option<Vec<_>> = archive.file_names().map(|name| Some(name.ok()?.into_owned())).collect();
        let names = names.context(NOT_ONE)?;
        // Explorer packs a folder with its own name.
        let top = names
            .iter()
            .filter_map(|name| name.strip_suffix(MANIFEST))
            .find(|top| top.is_empty() || top.find('/') == Some(top.len() - 1))
            .filter(|top| names.iter().all(|name| name.starts_with(top)));
        let top = top.context(NOT_ONE)?;
        let mut files = Files::default();
        for i in 0..archive.len() {
            let file = archive.by_index(i).ok().context(NOT_ONE)?;
            if file.is_dir() {
                continue;
            }
            let path = file.name().ok().and_then(|name| Some(name.strip_prefix(top)?.to_owned())).context(NOT_ONE)?;
            files.add(path, file)?;
        }
        files.package()
    }

    /// Reads the plugin that lies unpacked in `folder`.
    pub fn unpacked(folder: &Path) -> Result<Self> {
        let mut files = Files::default();
        files.add_folder(folder, "")?;
        files.package()
    }

    /// Returns what tells these files from any others: the SHA-256 of all of them with their names.
    pub fn sum(&self) -> String {
        let mut sum = Sha256::new();
        for (path, bytes) in &self.files {
            for held in [path.as_bytes(), bytes] {
                sum.update((held.len() as u64).to_le_bytes());
                sum.update(held);
            }
        }
        sum.finalize().iter().fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
    }

    /// Writes the files to `folder`, which is empty or not there.
    pub fn write(&self, folder: &Path) -> Result<()> {
        for (path, bytes) in &self.files {
            let path = folder.join(path);
            fs::create_dir_all(path.parent().unwrap_or(folder))?;
            fs::write(path, bytes)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{folder, packed, MANIFEST_TEXT};
    use super::*;

    #[test]
    fn a_packed_plugin_is_the_same_as_its_folder_with_or_without_the_folders_name() {
        let to = folder("package-same");
        let files = [
            ("data/a-plugin.json", "3"),
            (".git/x", "4"),
            ("plugin.json", MANIFEST_TEXT),
            ("main.js", "1"),
            ("data/table.bin", "2"),
        ];
        let plain = Package::packed(&packed(&to, "plain", &files)).unwrap();
        let named = files.map(|(name, text)| (format!("hashes/{name}"), text));
        let within = Package::packed(&packed(&to, "within", &named)).unwrap();
        plain.write(&to.join("out")).unwrap();
        let unpacked = Package::unpacked(&to.join("out")).unwrap();
        assert_eq!([within.sum(), unpacked.sum()], [plain.sum(), plain.sum()]);
        fs::write(to.join("out/data/table.bin"), "3").unwrap();
        assert_ne!(Package::unpacked(&to.join("out")).unwrap().sum(), plain.sum());
    }

    #[test]
    fn a_file_that_would_leave_the_folder_or_stand_for_another_is_refused() {
        let to = folder("package-names");
        for name in [
            "Data/x",
            "../up.js",
            "/up.js",
            "a/../../up.js",
            "C:up.js",
            "a\\up.js",
            "nul.txt",
            "MAIN.js",
            "up.js.",
            "a//b",
        ] {
            let files = [("plugin.json", MANIFEST_TEXT), ("main.js", "1"), ("data/y", "1"), (name, "2")];
            let error = Package::packed(&packed(&to, "named", &files)).err().unwrap().to_string();
            assert!(error.contains("an unsupported name"), "{name}: {error}");
        }
    }

    #[test]
    fn what_is_no_plugin_is_told_apart_from_one_that_is_too_large() {
        let to = folder("package-size");
        let error = |path: &Path| Package::packed(path).err().unwrap().to_string();
        fs::write(to.join("text"), "text").unwrap();
        assert_eq!(error(&to.join("text")), NOT_ONE);
        assert_eq!(error(&packed(&to, "other", &[("main.js", "1")])), NOT_ONE);
        assert_eq!(error(&packed(&to, "bare", &[("plugin.json", MANIFEST_TEXT)])), "This plugin has no main.js.");
        // It packs to a few kilobytes.
        let long = " ".repeat(MOST as usize);
        let files = [("plugin.json", MANIFEST_TEXT), ("main.js", &*long)];
        assert_eq!(error(&packed(&to, "long", &files)), TOO_LARGE);
    }
}
