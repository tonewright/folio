// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use super::*;
use crate::fault::Fault;
use crate::packet::unpack;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const MANIFEST_TEXT: &str = r#"{ "api": 1, "id": "hashes", "name": "Hashes", "version": "1.0.0", "author": "Someone",
    "kinds": ["texture"], "reads": ["pixels"] }"#;

/// Returns an empty folder. Each test has its own, as they run side by side.
pub fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("OUT_DIR")).join("tests/plugins").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Packs `files` as the plugin `name` in the folder `to`, and returns its path.
pub fn packed(to: &Path, name: &str, files: &[(impl AsRef<str>, &str)]) -> PathBuf {
    let path = to.join(format!("{name}.folioplugin"));
    let mut archive = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    for (name, text) in files {
        archive.start_file(name.as_ref(), zip::write::SimpleFileOptions::default()).unwrap();
        archive.write_all(text.as_bytes()).unwrap();
    }
    archive.finish().unwrap();
    path
}

fn listed(store: &Store) -> Vec<(String, bool, bool)> {
    store.list().unwrap().into_iter().map(|held| (held.id, held.on, held.changed)).collect()
}

fn hashes(on: bool, changed: bool) -> Vec<(String, bool, bool)> {
    vec![("hashes".into(), on, changed)]
}

#[test]
fn a_plugin_runs_once_it_is_allowed_and_until_its_files_change() {
    let home = folder("store-allowed");
    let store = Store::new(home.clone(), None);
    let path = packed(&home, "hashes", &[("plugin.json", MANIFEST_TEXT), ("main.js", "first")]);
    let offer = store.offer(&path).unwrap();
    assert!(offer.replaces.is_none() && offer.more.len() == 1);
    store.add(&path, &offer.sum).unwrap();
    assert_eq!(listed(&store), hashes(true, false));
    let files = store.files("hashes").unwrap();
    let (header, body) = unpack(&files);
    assert_eq!((&header["files"][0], &body[..5]), (&serde_json::json!(["main.js", 5]), &b"first"[..]));

    let script = home.join("plugins/hashes/main.js");
    fs::write(&script, "other").unwrap();
    assert_eq!(listed(&store), hashes(false, true));
    assert!(store.files("hashes").unwrap_err().to_string() == "plugin-changed");
    let sum = store.list().unwrap().remove(0).sum;
    store.allow("hashes", Some(&sum)).unwrap();
    assert_eq!(listed(&store), hashes(true, false));
    store.allow("hashes", None).unwrap();
    assert_eq!(listed(&store), hashes(false, false));
    store.remove("hashes").unwrap();
    assert_eq!(listed(&store), []);
}

#[test]
fn what_a_person_was_asked_about_is_what_is_added() {
    let home = folder("store-asked");
    let store = Store::new(home.clone(), None);
    let pack = |script| packed(&home, "hashes", &[("plugin.json", MANIFEST_TEXT), ("main.js", script)]);
    let sum = store.offer(&pack("asked")).unwrap().sum;
    let path = pack("another");
    assert!(store.add(&path, &sum).unwrap_err().to_string() == "plugin-file-changed");
    assert_eq!(listed(&store), []);
}

#[test]
fn a_newer_version_takes_the_place_of_a_plugin_and_tells_what_more_it_reads() {
    let home = folder("store-newer");
    let store = Store::new(home.clone(), None);
    let old = packed(&home, "old", &[("plugin.json", MANIFEST_TEXT), ("main.js", "old"), ("left.bin", "old")]);
    store.add(&old, &store.offer(&old).unwrap().sum).unwrap();
    let text = MANIFEST_TEXT.replace(r#"["pixels"]"#, r#"["pixels", "bytes"]"#);
    let new = packed(&home, "new", &[("plugin.json", &text), ("main.js", "new")]);
    let offer = store.offer(&new).unwrap();
    assert_eq!(
        (serde_json::to_value(offer.more).unwrap(), offer.replaces.is_some()),
        (serde_json::json!(["bytes"]), true)
    );
    store.add(&new, &offer.sum).unwrap();
    assert_eq!(listed(&store), hashes(true, false));
    assert!(!home.join("plugins/hashes/left.bin").exists());
}

#[test]
fn a_folder_that_another_program_put_there_waits_to_be_turned_on() {
    let home = folder("store-put");
    let own = home.join("own");
    for (folder, script) in [("plugins/hashes", "1"), ("plugins/other", "1"), ("own/mine", "1"), ("own/odd", "1")] {
        fs::create_dir_all(home.join(folder)).unwrap();
        fs::write(home.join(folder).join("plugin.json"), MANIFEST_TEXT).unwrap();
        fs::write(home.join(folder).join("main.js"), script).unwrap();
    }
    fs::write(own.join("mine/plugin.json"), MANIFEST_TEXT.replace("\"hashes\"", "\"mine\"")).unwrap();
    let store = Store::new(home, Some(own));
    let found = store.list().unwrap();
    let states: Vec<_> = found.iter().map(|held| (&*held.id, held.on, held.own)).collect();
    // The author's own runs as it is.
    assert_eq!(states, [("hashes", false, false), ("mine", true, true), ("odd", false, true), ("other", false, false)]);
    assert_eq!(found[3].problem.as_ref().unwrap().code, Fault::PluginFolder);
    assert!(store.files("mine").is_ok() && store.files("hashes").is_err() && store.files("odd").is_err());
    for id in ["../own/mine", "..", ".", ""] {
        assert!(store.files(id).is_err() && store.remove(id).is_err(), "{id}");
    }
    assert!(store.files("mine").is_ok());
}
