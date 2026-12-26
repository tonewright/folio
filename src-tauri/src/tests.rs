// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Tests that open whole archives: the generated sample, paks made for one claim, and an installed game where one is
//! named.

use crate::engine::Engine;
use crate::library::{self, Library, Report, Status};
use crate::packet::unpack;
use crate::profiles::{sample, Profile};
use std::fs;
use std::path::PathBuf;
use urtext_unreal_fixtures::{header_len, package, pak, texture, Bulk, Export, File, Material, KEY, OTHER};

/// Returns an empty folder. Each test has its own, as they run side by side.
fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("OUT_DIR")).join("tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn text(path: PathBuf) -> String {
    path.to_str().unwrap().into()
}

/// Returns a pak with one file, `Game/Note.txt`, that holds `note`.
fn note(note: &str, key: Option<&[u8; 32]>) -> Vec<u8> {
    let encrypted = key.map(|_| 0);
    pak(&[File { path: "Game/Note.txt", data: note.into(), compressed: false, encrypted }], false, key).bytes
}

/// Opens a game of one pak that holds `files`.
fn open_files(test: &str, engine: Engine, files: Vec<(&'static str, Vec<u8>)>) -> Library {
    let dir = folder(test);
    let file = |(path, data)| File { path, data, compressed: false, encrypted: None };
    let files: Vec<_> = files.into_iter().map(file).collect();
    fs::write(dir.join("Game.pak"), pak(&files, engine == Engine::Kuro, None).bytes).unwrap();
    library::open(Profile { folders: vec![text(dir)], engine, ..Profile::default() }).unwrap().0
}

fn statuses(report: &Report) -> Vec<(&str, Status)> {
    report.archives.iter().map(|row| (row.name.as_str(), row.status)).collect()
}

fn open_sample(test: &str) -> (Library, Report) {
    library::open(sample(&folder(test)).unwrap()).unwrap()
}

#[test]
fn the_sample_mounts_whole() {
    let (library, report) = open_sample("mounts");
    assert_eq!(statuses(&report), [("Art.pak", Status::Mounted), ("Study.utoc", Status::Mounted)]);
    assert_eq!((report.files, report.packages), (31, 16));
    assert_eq!(library.paths.all().len(), 31);
}

#[test]
fn a_preview_tells_a_texture_a_mesh_and_a_file_apart() {
    let (library, _) = open_sample("preview");
    let preview = |name| library.preview(library.paths.search(name, false, 0, 1).paths[0]).unwrap();

    let packet = preview("T_Jade.uasset");
    let (header, body) = unpack(&packet);
    assert_eq!((header["kind"].as_str(), body.len()), (Some("Texture"), 64 * 64 * 4));
    assert_eq!((header["width"].as_u64(), header["info"]["Format"].as_str()), (Some(64), Some("PF_BC7")));

    let packet = preview("SM_Elixir.uasset");
    let (header, _) = unpack(&packet);
    assert_eq!((header["kind"].as_str(), header["info"]["Triangles"].as_u64()), (Some("Static mesh"), Some(21_760)));

    let packet = preview("T_Amber.uexp");
    let (header, body) = unpack(&packet);
    assert_eq!((header["kind"].as_str(), body.len()), (Some("File"), 2048));
    assert!(header["size"].as_u64() > Some(2048));

    assert_eq!(library.preview("../unknown").unwrap_err().to_string(), "This file is not mounted.");
}

#[test]
fn a_thumbnail_is_a_picture_only_for_a_texture() {
    let (library, _) = open_sample("thumbnail");
    for path in library.paths.search("", true, 0, 80).paths {
        let packet = library.thumbnail(path).unwrap();
        let (header, body) = unpack(&packet);
        let expected = if path.contains("/T_") { ("Texture", 64 * 64 * 4) } else { ("StaticMesh", 0) };
        assert_eq!((header["kind"].as_str().unwrap(), body.len()), expected, "{path}");
    }
}

#[test]
fn a_texture_shows_its_largest_level_that_fits() {
    let levels = [512, 128].map(|side: usize| (side as u32, Bulk::Inline(vec![0; side * side])));
    let data = texture(false, None, &levels, false, header_len(1));
    let export = Export { class: -1, outer: 0, name: "T_Skin", flags: 0, data };
    let (uasset, uexp) = package(&[export], 1, 522, None);
    let library = open_files("levels", Engine::Ue4, vec![("Game/T.uasset", uasset), ("Game/T.uexp", uexp)]);
    let width = |packet: Vec<u8>| unpack(&packet).0["width"].as_u64();
    assert_eq!(width(library.preview("Game/T.uasset").unwrap()), Some(512));
    assert_eq!(width(library.thumbnail("Game/T.uasset").unwrap()), Some(128));
}

#[test]
fn a_material_links_its_parent_and_textures_where_they_are_mounted() {
    let textures = vec![("BaseColor", -4), ("NormalMap", -6)];
    let instance = Material { class: "MaterialInstanceConstant", parent: -2, textures, ..Material::default() };
    let (uasset, uexp) = instance.package();
    let base = "Client/Content/Body/T_Hair_D.uasset";
    let files = vec![
        ("Client/Content/Body/MI_Hair.uasset", uasset),
        ("Client/Content/Body/MI_Hair.uexp", uexp),
        (base, vec![0]),
    ];
    let library = open_files("material", Engine::Kuro, files);
    let packet = library.preview("Client/Content/Body/MI_Hair.uasset").unwrap();
    let (header, _) = unpack(&packet);
    assert_eq!(header["kind"], "Material instance");
    let links = serde_json::json!([
        { "label": "Parent", "name": "/Game/Body/MI_Base", "path": null },
        { "label": "BaseColor", "name": "/Game/Body/T_Hair_D", "path": base },
        { "label": "NormalMap", "name": "/Game/Body/T_Hair_N_1", "path": null },
    ]);
    assert_eq!(header["links"], links);
}

#[test]
fn a_json_key_file_opens_the_archives_its_keys_fit() {
    let dir = folder("keys");
    fs::write(dir.join("Ours.pak"), note("read", Some(&KEY))).unwrap();
    fs::write(dir.join("Theirs.pak"), note("never", Some(&OTHER))).unwrap();
    let hex: String = KEY.iter().map(|byte| format!("{byte:02X}")).collect();
    let unused = "0".repeat(64);
    let json = format!(r#"{{"mainKey":"0x{unused}","dynamicKeys":[{{"guid":"00","key":"0x{hex}"}}]}}"#);
    fs::write(dir.join("keys.json"), json).unwrap();

    let keyfile = text(dir.join("keys.json"));
    let (library, report) = library::open(Profile { folders: vec![text(dir)], keyfile, ..Profile::default() }).unwrap();
    assert_eq!(statuses(&report), [("Ours.pak", Status::Mounted), ("Theirs.pak", Status::Locked)]);
    let packet = library.preview("Game/Note.txt").unwrap();
    assert_eq!(unpack(&packet).1, b"read");
}

#[test]
fn a_later_folder_replaces_the_files_of_an_earlier_one() {
    let (base, patch) = (folder("base"), folder("patch"));
    fs::write(base.join("A.pak"), note("old", None)).unwrap();
    fs::write(patch.join("A.pak"), note("new", None)).unwrap();
    let folders = vec![text(base), text(patch)];
    let (library, report) = library::open(Profile { folders, ..Profile::default() }).unwrap();
    assert_eq!((statuses(&report).len(), report.files), (2, 1));
    assert_eq!(unpack(&library.preview("Game/Note.txt").unwrap()).1, b"new");
}

#[test]
fn a_broken_archive_is_reported_beside_those_that_open() {
    let dir = folder("broken");
    fs::write(dir.join("Broken.pak"), [0; 300]).unwrap();
    fs::write(dir.join("Good.pak"), note("read", None)).unwrap();
    let (_, report) = library::open(Profile { folders: vec![text(dir)], ..Profile::default() }).unwrap();
    assert_eq!(statuses(&report), [("Broken.pak", Status::Failed), ("Good.pak", Status::Mounted)]);
}

#[test]
fn a_profile_that_cannot_open_says_why() {
    let dir = text(folder("empty"));
    let missing = format!("{dir}/missing");
    let profile = |folders: &[&str]| Profile {
        folders: folders.iter().map(|&folder| folder.to_owned()).collect(),
        ..Profile::default()
    };
    for (profile, message) in [
        (profile(&[]), "Choose a Paks folder.".to_owned()),
        (profile(&[&dir]), "No .pak or .utoc files found.".into()),
        (profile(&[&missing]), "Cannot open folder".into()),
        (Profile { keyfile: missing.clone(), ..profile(&[&dir]) }, "Cannot read the selected key file".into()),
    ] {
        assert_eq!(library::open(profile).err().unwrap().to_string(), message);
    }
}

/// Opens the game in `FOLIO_PAKS` and prints what it found. `FOLIO_ENGINE`, `FOLIO_PROCESS`, `FOLIO_KEYS` and
/// `FOLIO_MAPPINGS` fill in the rest of the profile.
#[test]
#[ignore = "needs an installed game, closed, and FOLIO_PAKS"]
fn an_installed_game_mounts() {
    let var = |name| std::env::var(name).unwrap_or_default();
    let engine = match var("FOLIO_ENGINE").as_str() {
        "kuro" => Engine::Kuro,
        "ue4" => Engine::Ue4,
        _ => Engine::Stock,
    };
    let (library, report) = library::open(Profile {
        folders: vec![std::env::var("FOLIO_PAKS").unwrap()],
        engine,
        process: var("FOLIO_PROCESS"),
        keyfile: var("FOLIO_KEYS"),
        mappings: var("FOLIO_MAPPINGS"),
        ..Profile::default()
    })
    .unwrap();
    let mounted = statuses(&report).iter().filter(|(_, status)| *status == Status::Mounted).count();
    println!("{mounted} of {} archives mounted, {} locked", report.archives.len(), report.locked);
    println!("{} files, {} packages", report.files, report.packages);
    for query in ["a", "actor", "actor 10"] {
        let start = std::time::Instant::now();
        let count = library.paths.search(query, false, 0, 80).count;
        println!("{count} matches for {query:?} in {:?}", start.elapsed());
    }
    if let Some(path) = library.paths.all().first() {
        println!("{} preview bytes", library.preview(path).unwrap().len());
    }
}
