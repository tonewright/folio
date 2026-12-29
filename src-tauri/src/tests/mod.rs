// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Tests that open whole archives: the sample of `examples/sample`, paks made for one claim, and an installed game where one is
//! named.

use crate::catalogue::Query;
use crate::kind::Kind;
use crate::library::{self, File, Report, Status};
use crate::packet::unpack;
use crate::profiles::Profile;
use crate::views::{View, Viewer};
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;
use urtext_unreal_fixtures::{header_len, package, pak, texture, Bulk, Export, File as Packed, KEY, OTHER};

mod extract;
mod motion;
#[path = "../../examples/sample/library/mod.rs"]
mod sample;
mod unity;
mod views;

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
    pak(&[Packed { path: "Game/Note.txt", data: note.into(), compressed: false, encrypted }], false, key).bytes
}

type Files = Vec<(&'static str, Vec<u8>)>;

/// Opens a game of one pak that holds `files`.
fn open_files(test: &str, engine: &str, files: Files) -> Viewer {
    open_paks(test, engine, vec![("Game.pak", files)])
}

fn open_paks(test: &str, engine: &str, paks: Vec<(&str, Files)>) -> Viewer {
    let dir = folder(test);
    for (name, files) in paks {
        let file = |(path, data)| Packed { path, data, compressed: false, encrypted: None };
        let files: Vec<_> = files.into_iter().map(file).collect();
        fs::write(dir.join(name), pak(&files, engine == "kuro", None).bytes).unwrap();
    }
    opened(Profile { folders: vec![text(dir)], engine: engine.into(), ..Profile::default() }).0
}

fn opened(profile: Profile) -> (Viewer, Report) {
    let (library, report) = library::open(profile, None).unwrap();
    (Viewer::new(library), report)
}

fn statuses(report: &Report) -> Vec<(&str, Status)> {
    report.archives.iter().map(|row| (row.name.as_str(), row.status)).collect()
}

pub fn open_sample(test: &str) -> (Viewer, Report) {
    opened(sample_profile(test))
}

fn sample_profile(test: &str) -> Profile {
    static FILES: LazyLock<[(&str, Vec<u8>); 5]> = LazyLock::new(sample::files);
    let dir = folder(test);
    for (name, bytes) in &*FILES {
        fs::write(dir.join(name), bytes).unwrap();
    }
    let mappings = text(dir.join("Study.usmap"));
    Profile { folders: vec![text(dir)], engine: "ue4".into(), mappings, ..Profile::default() }
}

#[test]
fn the_sample_mounts_whole_and_a_patch_removes_a_file() {
    let (viewer, report) = open_sample("mounts");
    let names = ["Art.pak", "Study.utoc", "Art_P.pak"];
    assert_eq!(statuses(&report), names.map(|name| (name, Status::Mounted)));
    assert_eq!((report.files, report.assets), (23, 20));
    let draft = |archive| viewer.about(&File { path: "Client/Config/Draft.ini".into(), archive });
    assert_eq!(draft(None).unwrap_err().to_string(), "This file is not in the open archives.");
    assert_eq!(draft(Some(0)).unwrap().holders, [0]);
}

#[test]
fn a_replaced_file_can_still_be_read_from_its_own_archive() {
    let (viewer, _) = open_sample("replaced");
    let read = |archive| {
        let file = File { path: "Client/Content/Art/T_Jade.uasset".into(), archive };
        (viewer.about(&file).unwrap(), unpack(&viewer.picture(&file, None).unwrap()).1.to_vec())
    };
    let (new, old) = (read(None), read(Some(0)));
    assert_eq!((new.0.archive, new.0.holders, new.0.current), (2, vec![0, 2], true));
    assert_eq!((old.0.archive, old.0.holders, old.0.current), (0, vec![0, 2], false));
    assert_ne!(new.1, old.1);
    assert_eq!(read(Some(2)).1, new.1);
    let elsewhere = File { path: "Client/Content/Art/T_Amber.uasset".into(), archive: Some(2) };
    assert_eq!(viewer.picture(&elsewhere, None).unwrap_err().to_string(), "This file is not in the open archives.");
}

#[test]
fn the_files_of_a_folder_are_counted_and_found_by_kind() {
    let (viewer, _) = open_sample("kinds");
    let query = Query { folder: "Client/Content/".into(), ..Query::default() };
    let expected = [
        (Kind::Texture, 15),
        (Kind::Mesh, 2),
        (Kind::Material, 1),
        (Kind::Table, 1),
        (Kind::Package, 1),
        (Kind::Text, 1),
        (Kind::Other, 1),
    ];
    assert_eq!(viewer.library.kinds(&query).unwrap(), expected.into());
    let meshes = Query { kind: Some(Kind::Mesh), ..query };
    let found = viewer.library.search(&meshes, 0, 80).unwrap();
    assert_eq!((found.count, &*found.paths[0]), (2, "Client/Content/Art/SM_Bisque.uasset"));
    assert_eq!(viewer.library.place(&meshes, "client/content/art/sm_elixir.uasset").unwrap(), Some(1));
}

#[test]
fn a_package_whose_parts_a_patch_replaces_is_read_whole_from_its_own_archive() {
    let base = vec![("Game/T.uasset", b"head".to_vec()), ("Game/T.uexp", b"old".to_vec())];
    let paks = vec![("Game.pak", base), ("Game_P.pak", vec![("Game/T.uexp", b"new".to_vec())])];
    let viewer = open_paks("parts", "stock", paks);
    let read = |archive| {
        let file = File { path: "Game/T.uasset".into(), archive };
        (viewer.about(&file).unwrap().current, viewer.bytes(&file, ".uexp", 0, 9).unwrap())
    };
    assert_eq!((read(None), read(Some(0))), ((true, b"new".to_vec()), (false, b"old".to_vec())));
}

#[test]
fn a_package_that_a_patch_replaces_keeps_its_kind_in_its_own_archive() {
    let export = |data| Export { class: -1, outer: 0, name: "T_Skin", flags: 0, data };
    let data = texture(false, None, &[(4, Bulk::Inline(vec![0; 16]))], false, header_len(1));
    let (uasset, uexp) = package(&[export(data)], 1, 522, None);
    let base = vec![("Game/T.uasset", uasset), ("Game/T.uexp", uexp)];
    let paks = vec![("Game.pak", base), ("Game_P.pak", vec![("Game/T.uasset", vec![1; 64])])];
    let viewer = open_paks("older", "ue4", paks);
    let kinds = |archive| viewer.library.kinds(&Query { archive, ..Query::default() }).unwrap();
    assert_eq!(kinds(None), [(Kind::Package, 1)].into());
    assert_eq!(kinds(Some(0)), [(Kind::Texture, 1)].into());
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
    let (viewer, report) = opened(Profile { folders: vec![text(dir)], keyfile, ..Profile::default() });
    assert_eq!(statuses(&report), [("Ours.pak", Status::Mounted), ("Theirs.pak", Status::Locked)]);
    assert_eq!(viewer.bytes(&File::seen("Game/Note.txt"), "", 0, 99).unwrap(), b"read");
}

#[test]
fn a_later_folder_replaces_the_files_of_an_earlier_one() {
    let (base, patch) = (folder("base"), folder("patch"));
    fs::write(base.join("A.pak"), note("old", None)).unwrap();
    fs::write(patch.join("A.pak"), note("new", None)).unwrap();
    let folders = vec![text(base), text(patch)];
    let (viewer, report) = opened(Profile { folders, ..Profile::default() });
    assert_eq!((statuses(&report).len(), report.files), (2, 1));
    assert_eq!(viewer.bytes(&File::seen("Game/Note.txt"), "", 0, 99).unwrap(), b"new");
}

#[test]
fn a_broken_archive_is_reported_beside_those_that_open() {
    let dir = folder("broken");
    fs::write(dir.join("Broken.pak"), [0; 300]).unwrap();
    fs::write(dir.join("Good.pak"), note("read", None)).unwrap();
    let (_, report) = opened(Profile { folders: vec![text(dir)], ..Profile::default() });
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
        (profile(&[]), "Add the folder with the game’s files.".to_owned()),
        (profile(&[&dir]), "No .pak or .utoc files found.".into()),
        (profile(&[&missing]), "Cannot open this folder".into()),
        (Profile { keyfile: missing.clone(), ..profile(&[&dir]) }, "Cannot read the key file".into()),
        (Profile { engine: "unity".into(), ..profile(&[&dir]) }, "No files of a Unity game found.".into()),
        (
            Profile { engine: "later".into(), ..profile(&[&dir]) },
            "This version of Folio does not have the game’s engine preset. Choose another in its settings.".into(),
        ),
    ] {
        assert_eq!(library::open(profile, None).err().unwrap().to_string(), message);
    }
}

/// Opens the game in `FOLIO_PAKS` and prints how long each step takes. `FOLIO_ENGINE`, `FOLIO_PROCESS`, `FOLIO_KEYS` and
/// `FOLIO_MAPPINGS` fill in the rest of the profile.
#[test]
#[ignore = "needs an installed game, closed, and FOLIO_PAKS"]
fn an_installed_game_mounts() {
    let var = |name| std::env::var(name).unwrap_or_default();
    let profile = Profile {
        folders: vec![std::env::var("FOLIO_PAKS").unwrap()],
        engine: Some(var("FOLIO_ENGINE")).filter(|id| !id.is_empty()).unwrap_or(Profile::default().engine),
        process: var("FOLIO_PROCESS"),
        keyfile: var("FOLIO_KEYS"),
        mappings: var("FOLIO_MAPPINGS"),
        ..Profile::default()
    };
    let (viewer, report) = timed("open", || opened(profile));
    let mounted = statuses(&report).iter().filter(|(_, status)| *status == Status::Mounted).count();
    println!("{mounted} of {} archives mounted, {} locked", report.archives.len(), report.locked);
    println!("{} files, {} assets", report.files, report.assets);

    let mut folder = String::new();
    while let Some(next) =
        timed("folders", || viewer.library.subfolders(None, &folder)).into_iter().max_by_key(|f| f.files)
    {
        folder = next.path;
    }
    let query = |text: &str| Query { text: text.into(), ..Query::default() };
    for text in ["", "a", "actor", "actor 10"] {
        println!(
            "{} matches for {text:?}",
            timed("search", || viewer.library.search(&query(text), 0, 80).unwrap()).count
        );
    }
    let largest = Query { folder, ..Query::default() };
    println!("kinds in the largest folder: {:?}", timed("kinds", || viewer.library.kinds(&largest)));
    let paths = viewer.library.search(&largest, 0, 40).unwrap().paths;
    println!(
        "{} thumbnails",
        timed("thumbnails", || paths.iter().filter(|p| viewer.thumbnail(&File::seen(p)).is_ok()).count())
    );
    for path in paths.iter().take(2) {
        let about = timed("about", || viewer.about(&File::seen(path)).unwrap());
        println!("{:?} {:?} {:?}", about.kind, about.views, about.problem);
    }
}

fn timed<T>(what: &str, work: impl FnOnce() -> T) -> T {
    let start = std::time::Instant::now();
    let result = work();
    println!("{what}: {:?}", start.elapsed());
    result
}

#[test]
fn the_archives_below_a_folder_mount_by_version_and_patches_after_all_others() {
    let dir = folder("below");
    let put = |at: &str, name: &str, path: &'static str, held: &str| {
        fs::create_dir_all(dir.join(at)).unwrap();
        let file = Packed { path, data: held.into(), compressed: false, encrypted: None };
        fs::write(dir.join(at).join(name), pak(&[file], false, None).bytes).unwrap();
    };
    put("", "A_P.pak", "Game/A.txt", "patch");
    put("4.0.10", "A.pak", "Game/A.txt", "base");
    put("4.0.10", "B.pak", "Game/B.txt", "new");
    put("4.0.9", "B.pak", "Game/B.txt", "old");
    let (viewer, report) = opened(Profile { folders: vec![text(dir)], ..Profile::default() });
    assert_eq!(statuses(&report), ["B.pak", "A.pak", "B.pak", "A_P.pak"].map(|name| (name, Status::Mounted)));
    let read = |path, archive| viewer.bytes(&File { path: String::from(path), archive }, "", 0, 99).unwrap();
    assert_eq!([read("Game/A.txt", None), read("Game/B.txt", None)], [b"patch".to_vec(), b"new".to_vec()]);
    // Of two archives with one name, each is opened alone from its own folder.
    assert_eq!(read("Game/B.txt", Some(0)), b"old");
}

#[test]
fn the_smaller_of_two_sets_of_textures_is_passed_over_where_the_game_has_both() {
    let dir = folder("sizes");
    for set in ["HD", "UHD", "Pack_HD", "Pack_UHD", "Lone_HD"] {
        fs::create_dir_all(dir.join(set)).unwrap();
        fs::write(dir.join(set).join(format!("{set}.pak")), vec![0; 300]).unwrap();
    }
    let names = |engine| {
        let profile = Profile { folders: vec![text(dir.clone())], engine: String::from(engine), ..Profile::default() };
        let (_, report) = opened(profile);
        report.archives.into_iter().map(|row| row.name).collect::<Vec<_>>()
    };
    assert_eq!(names("kuro"), ["Lone_HD.pak", "Pack_UHD.pak", "UHD.pak"]);
    assert_eq!(names("stock").len(), 5);
}
