// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Tests that write the files of an open game to a folder.

use super::*;
use crate::extract::{extract, measure, Format, Job, Options, Pick, Picture, Summary};
use crate::library::Library;
use inlay::Parsed;
use serde_json::Value;
use std::path::Path;
use tessitura::{Dds, Header};
use urtext_unreal_fixtures::{skeletal_mesh, FixtureLod, FixtureSection, CLASSES};

const ORIGINAL: Options = Options { format: Format::Original, textures: Picture::Png };
pub const PNG: Options = Options { format: Format::Ready, textures: Picture::Png };
pub const DDS: Options = Options { format: Format::Ready, textures: Picture::Dds };

pub fn below(folder: &str, archive: Option<usize>) -> Pick {
    let query = Query { folder: folder.into(), archive, ..Query::default() };
    Pick::Files { query, except: Vec::new() }
}

pub fn run(library: &Library, picks: &[Pick], to: &Path, options: Options) -> Summary {
    extract(library, picks, to, options, &Job::default(), |_| {}).unwrap()
}

/// Returns the path of every file below `folder`, sorted.
pub fn held(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut left = vec![folder.to_owned()];
    while let Some(next) = left.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => left.push(path),
                false => found.push(text(path.strip_prefix(folder).unwrap().into()).replace('\\', "/")),
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_folder_is_extracted_as_the_game_has_it_with_every_part_of_its_packages() {
    let packed = vec![
        ("Game/A/T.uasset", vec![1; 10]),
        ("Game/A/T.uexp", vec![2; 20]),
        ("Game/A/T.ubulk", vec![3; 30]),
        ("Game/A/Deep/note.txt", b"note".to_vec()),
        ("Game/A/empty.bin", vec![]),
        ("Game/B/other.txt", b"other".to_vec()),
    ];
    let library = open_files("extract-original", "stock", packed.clone()).library;
    let (to, picks) =
        (folder("extract-original-to"), [below("Game/A/", None), Pick::File(File::seen("Game/A/T.uasset"))]);
    let amounts = measure(&library, &picks).unwrap();
    let told = [&amounts.picks[..], &[amounts.total]].concat();
    assert_eq!(told.iter().map(|amount| (amount.files, amount.bytes)).collect::<Vec<_>>(), [(3, 64), (1, 60), (3, 64)]);

    let made = run(&library, &picks, &to, ORIGINAL);
    assert_eq!((made.progress.files, made.progress.done, made.progress.bytes, made.progress.problems), (3, 3, 64, 0));
    let mut wanted: Vec<_> = packed.iter().filter(|(path, _)| path.starts_with("Game/A/")).collect();
    wanted.sort();
    assert_eq!(held(&to), wanted.iter().map(|(path, _)| *path).collect::<Vec<_>>());
    for (path, bytes) in wanted {
        assert_eq!(&fs::read(to.join(path)).unwrap(), bytes, "{path}");
    }
}

#[test]
fn a_pick_leaves_out_the_files_it_excepts() {
    let packed = ["Game/a.txt", "Game/b.txt", "Game/c.txt"].map(|path| (path, path.as_bytes().to_vec())).to_vec();
    let library = open_files("extract-except", "stock", packed).library;
    let to = folder("extract-except-to");
    let picks =
        r#"[{"files":{"query":{"archive":null,"folder":"Game/","text":"","kind":null},"except":["Game/b.txt"]}}]"#;
    run(&library, &serde_json::from_str::<Vec<Pick>>(picks).unwrap(), &to, ORIGINAL);
    assert_eq!(held(&to), ["Game/a.txt", "Game/c.txt"]);
}

#[test]
fn an_archive_is_extracted_in_its_own_version() {
    let library = open_sample("extract-archive").0.library;
    let to = folder("extract-archive-to");
    let jade = "Client/Content/Art/T_Jade";
    let mut made = Vec::new();
    for archive in [None, Some(0), Some(2)] {
        let picks = [Pick::File(File { path: format!("{jade}.uasset"), archive })];
        assert_eq!(run(&library, &picks, &to, DDS).progress.problems, 0);
        made.push(fs::read(to.join(format!("{jade}.dds"))).unwrap());
    }
    assert_eq!(made[0], made[2]);
    assert_ne!(made[0], made[1]);
    // The patch removes this file, so only its own archive has it.
    run(&library, &[below("Client/Config/", Some(0))], &to, PNG);
    assert!(to.join("Client/Config/Draft.ini").is_file());
}

#[test]
fn packages_become_pictures_models_and_json_and_other_files_stay_as_they_are() {
    let library = open_sample("extract-ready").0.library;
    let to = folder("extract-ready-to");
    let made = run(&library, &[below("Client/Content/", None)], &to, PNG);
    assert_eq!((made.progress.problems, made.stopped), (0, false), "{:?}", made.listed);
    let held = held(&to);
    assert!(held.iter().all(|path| !path.ends_with(".uasset") && !path.ends_with(".uexp")), "{held:?}");
    let read = |path: &str| fs::read(to.join("Client/Content").join(path)).unwrap();

    let table: Value = serde_json::from_slice(&read("Data/DT_Glazes.json")).unwrap();
    assert_eq!(table[0]["class"], "DataTable");
    assert!(table[0]["rows"].as_object().is_some_and(|rows| !rows.is_empty()));

    let glb = read("Art/SM_Elixir.glb");
    let file = Parsed::validated(&glb).unwrap();
    file.validate_references().unwrap();
    let model = file.document();
    assert_eq!(model["materials"][0]["name"], "MI_JadeGlass");
    assert_eq!((model["images"][0]["uri"].as_str(), read("Art/T_Jade.png").is_empty()), (Some("T_Jade.png"), false));
    // One ring of its rim is too sharp for smooth normals.
    assert!(front(&file) > 0.95, "the triangles face away from their normals");
}

/// Extracts a mesh of four vertices and three bones, after `change` has changed its bytes.
fn extracted_body(test: &str, change: impl Fn(&mut Vec<u8>)) -> (Summary, PathBuf) {
    let section = FixtureSection { slot: 0, first: 0, triangles: 2, base_vertex: 0, vertices: 4, bones: vec![2, 0] };
    let mut data = skeletal_mesh(&[FixtureLod { sections: vec![section], inline: true }], false, 6, 4);
    change(&mut data);
    let (uasset, uexp) = package(&[Export { class: -3, outer: 0, name: CLASSES[2], flags: 0, data }], 1, 522, None);
    let files = vec![("Game/Body.uasset", uasset), ("Game/Body.uexp", uexp)];
    let to = folder(&format!("{test}-to"));
    let made = run(&open_files(test, "kuro", files).library, &[below("", None)], &to, PNG);
    (made, to.join("Game/Body.glb"))
}

#[test]
fn a_mesh_with_bones_keeps_them_and_the_weights_of_its_vertices() {
    let glb = fs::read(extracted_body("extract-bones", |_| {}).1).unwrap();
    let file = Parsed::validated(&glb).unwrap();
    file.validate_references().unwrap();
    let nodes = &file.document()["nodes"];
    assert_eq!([0, 1, 2, 3].map(|at| nodes[at]["name"].as_str().unwrap()), ["Root", "Head", "Tip", "Body"]);
    assert_eq!((&nodes[1]["children"][0], &nodes[3]["skin"]), (&2.into(), &0.into()));
    let set = file.influence_set(0, 0, 0, 3).unwrap();
    assert_eq!(set.joints.iter().map(|joints| joints[0]).collect::<Vec<_>>(), [2, 0, 2, 0]);
    assert!(set.weights.iter().all(|weights| *weights == [1., 0., 0., 0.]));
}

#[test]
fn a_mesh_whose_bones_have_no_place_is_not_converted() {
    // The first place of `Head`, 10 units from its parent.
    let lost = |data: &mut Vec<u8>| {
        let at = data.windows(4).position(|four| four == 10f32.to_le_bytes()).unwrap();
        data[at..at + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    };
    let (made, glb) = extracted_body("extract-lost", lost);
    assert!(made.listed[0].why.starts_with("The skeleton of this model is damaged"), "{}", made.listed[0].why);
    assert!(!glb.exists());
}

#[test]
fn a_converted_package_leaves_the_name_of_another_file_to_it() {
    let (sample, _) = open_sample("extract-names");
    let parts = folder("extract-names-parts");
    run(&sample.library, &[Pick::File(File::seen("Client/Content/Art/T_Jade.uasset"))], &parts, ORIGINAL);
    let mut packed = vec![("Client/Content/Art/t_jade.PNG", b"loose".to_vec())];
    for path in ["Client/Content/Art/T_Jade.uasset", "Client/Content/Art/T_Jade.uexp"] {
        packed.push((path, fs::read(parts.join(path)).unwrap()));
    }
    let library = open_files("extract-names-game", "stock", packed).library;
    let to = folder("extract-names-to");
    assert_eq!(run(&library, &[below("", None)], &to, PNG).progress.problems, 0);
    assert_eq!(held(&to), ["Client/Content/Art/T_Jade.uasset.png", "Client/Content/Art/t_jade.PNG"]);
    assert_eq!(fs::read(to.join("Client/Content/Art/t_jade.PNG")).unwrap(), b"loose");
}

#[test]
fn nothing_is_extracted_among_the_files_of_the_game() {
    let root = folder("extract-near");
    let game = root.join("Client/Content/Paks");
    fs::create_dir_all(&game).unwrap();
    let packed = Packed { path: "Client/Content/a.txt", data: b"a".to_vec(), compressed: false, encrypted: None };
    fs::write(game.join("Game.pak"), pak(&[packed], false, None).bytes).unwrap();
    let profile = Profile { folders: vec![text(root.join("Client/Content"))], ..Profile::default() };
    let (library, _) = library::open(profile, None).unwrap();
    let near = |to: &Path| extract(&library, &[below("", None)], to, ORIGINAL, &Job::default(), |_| {}).is_err();
    let beside = folder("extract-near-to");
    assert_eq!([&root, &game, &root.join("Client/Content"), &beside].map(|to| near(to)), [true, true, true, false]);
    // From here they would go to Client/Client/Content.
    assert!(!near(&root.join("Client")));
}

/// Returns the share of the triangles of a model that face where their normals point.
pub fn front(file: &Parsed) -> f64 {
    let read = |name: &str| {
        let held = file.attribute(0, 0, name).unwrap();
        let mut rows = vec![[0f32; 3]; held.count()];
        held.floats(0..held.count(), &mut rows).unwrap();
        rows
    };
    let (positions, normals, indices) = (read("POSITION"), read("NORMAL"), file.triangle_indices(0, 0).unwrap());
    let indices: Vec<_> = indices.iter().map(|&index| index as usize).collect();
    let (mut whole, mut facing) = (0, 0);
    for corners in indices.chunks_exact(3) {
        let [a, b, c] = [positions[corners[0]], positions[corners[1]], positions[corners[2]]];
        let (u, v): ([f32; 3], [f32; 3]) = (std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k]));
        let across = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if across.iter().any(|&v| v != 0.) {
            whole += 1;
            facing += usize::from((0..3).map(|k| across[k] * normals[corners[0]][k]).sum::<f32>() > 0.);
        }
    }
    f64::from(facing as u32) / f64::from(whole as u32)
}

#[test]
fn a_dds_file_holds_the_pixels_of_the_game_and_a_png_file_what_they_show() {
    let library = open_sample("extract-pictures").0.library;
    let to = folder("extract-pictures-to");
    let picks = [Pick::File(File::seen("Client/Content/Art/T_Jade.uasset"))];
    run(&library, &picks, &to, DDS);
    run(&library, &picks, &to, PNG);
    let dds = fs::read(to.join("Client/Content/Art/T_Jade.dds")).unwrap();
    let header = Header::read(&dds).unwrap();
    let shown = tessitura::decode(&Dds::read(&dds).unwrap(), 0).unwrap();
    assert_eq!((header.width, header.height), (shown.width, shown.height));

    let png = fs::File::open(to.join("Client/Content/Art/T_Jade.png")).unwrap();
    let mut png = png::Decoder::new(std::io::BufReader::new(png)).read_info().unwrap();
    let mut pixels = vec![0; png.output_buffer_size().unwrap()];
    let info = png.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (shown.width, shown.height));
    let size = info.color_type.samples();
    let same = |(a, b): (&[u8], &[u8])| a[..size] == b[..size];
    assert!(pixels.chunks_exact(size).zip(shown.rgba.chunks_exact(4)).all(same));
}

#[test]
fn a_package_that_cannot_be_read_is_noted_and_kept_as_it_is_while_the_others_go_on() {
    let files = vec![("Game/bad.uasset", b"broken".to_vec()), ("Game/nul.txt", vec![1]), ("Game/note.txt", vec![2])];
    let library = open_files("extract-broken", "stock", files).library;
    let to = folder("extract-broken-to");
    let made = run(&library, &[below("", None)], &to, PNG);
    assert_eq!((made.progress.done, made.progress.problems), (3, 2));
    assert_eq!(held(&to), ["Game/bad.uasset", "Game/note.txt"]);
    let listed = |path: &str| made.listed.iter().find(|problem| problem.path == path).unwrap();
    assert!(listed("Game/bad.uasset").original);
    assert_eq!(listed("Game/nul.txt").why, "Windows cannot store a file of this name.");
}

#[test]
fn a_stopped_extraction_writes_no_more() {
    let library = open_files("extract-stopped", "stock", vec![("Game/a.bin", vec![7])]).library;
    let (to, job) = (folder("extract-stopped-to"), Job::default());
    job.stop();
    let made = extract(&library, &[below("", None)], &to, ORIGINAL, &job, |_| {}).unwrap();
    assert!(made.stopped);
    assert_eq!((made.progress.done, held(&to)), (0, vec![]));
    let nothing = extract(&library, &[below("None/", None)], &to, ORIGINAL, &Job::default(), |_| {});
    assert_eq!(nothing.unwrap_err().to_string(), "There is nothing to extract.");
}
