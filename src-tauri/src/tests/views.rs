// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Each view of a file.

use super::*;
use crate::assets::look::{Coverage, Look};
use serde_json::{json, Value};

fn json(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap()
}

#[test]
fn a_file_has_the_views_that_its_kind_and_content_allow() {
    use View::*;
    let (viewer, _) = open_sample("about");
    let package = |first| vec![first, Properties, Uses, Bytes];
    for (path, kind, views) in [
        ("Content/Art/T_Amber.uasset", Kind::Texture, package(Picture)),
        ("Content/Art/SM_Elixir.uasset", Kind::Mesh, package(Model)),
        ("Content/Art/MI_JadeGlass.uasset", Kind::Material, package(Material)),
        ("Content/Data/DT_Glazes.uasset", Kind::Table, package(Table)),
        ("Content/Data/DA_Elixir.uasset", Kind::Package, vec![Properties, Uses, Bytes]),
        ("Content/Data/glazes.json", Kind::Text, vec![Text, Bytes]),
        ("Content/Data/kiln.bytes", Kind::Other, vec![Bytes]),
    ] {
        let about = viewer.about(&File::seen(&format!("Client/{path}"))).unwrap();
        assert_eq!((about.kind, about.views, about.problem), (kind, views, None), "{path}");
    }
    let asset = viewer.about(&File::seen("Client/Content/Data/DA_Elixir.uasset")).unwrap();
    assert_eq!(asset.class.as_deref(), Some("VesselDefinition"));
    assert_eq!(asset.parts.iter().map(|part| &*part.name).collect::<Vec<_>>(), [".uasset", ".uexp"]);
}

#[test]
fn a_package_that_cannot_be_read_still_shows_its_bytes_and_says_why() {
    let viewer = open_files("damaged", "stock", vec![("Game/A.uasset", vec![1; 64])]);
    let about = viewer.about(&File::seen("Game/A.uasset")).unwrap();
    assert_eq!((about.kind, about.views), (Kind::Package, vec![View::Bytes]));
    assert!(about.problem.is_some());
}

#[test]
fn a_texture_shows_its_largest_level_that_fits() {
    let levels = [512, 128].map(|side: usize| (side as u32, Bulk::Inline(vec![0; side * side])));
    let data = texture(false, None, &levels, false, header_len(1));
    let export = Export { class: -1, outer: 0, name: "T_Skin", flags: 0, data };
    let (uasset, uexp) = package(&[export], 1, 522, None);
    let viewer = open_files("levels", "ue4", vec![("Game/T.uasset", uasset), ("Game/T.uexp", uexp)]);
    let file = File::seen("Game/T.uasset");
    let (packet, small) = (viewer.picture(&file, None).unwrap(), viewer.thumbnail(&file).unwrap());
    let ((header, pixels), (small, _)) = (unpack(&packet), unpack(&small));
    assert_eq!((&header["width"], &header["full"], pixels.len()), (&json!(512), &json!([512, 512]), 512 * 512 * 4));
    assert_eq!((&small["width"], &small["kind"]), (&json!(128), &json!("texture")));
}

#[test]
fn a_thumbnail_is_a_picture_only_for_a_texture() {
    let (viewer, _) = open_sample("thumbnail");
    for (path, kind, bytes) in [
        ("Content/Art/T_Amber.uasset", "texture", 64 * 64 * 4),
        ("Content/Art/SM_Elixir.uasset", "mesh", 0),
        ("Config/DefaultGame.ini", "text", 0),
    ] {
        let packet = viewer.thumbnail(&File::seen(&format!("Client/{path}"))).unwrap();
        let (header, body) = unpack(&packet);
        assert_eq!((header["kind"].as_str().unwrap(), body.len()), (kind, bytes), "{path}");
    }
}

#[test]
fn a_model_is_a_payload_with_its_counts() {
    let (viewer, _) = open_sample("model");
    let packet = viewer.model(&File::seen("Client/Content/Art/SM_Elixir.uasset")).unwrap();
    let (header, payload) = unpack(&packet);
    assert_eq!((&header["triangles"], &header["bones"]), (&json!(21_760), &json!(0)));
    assert!(!payload.is_empty());
    let part = &header["parts"][0];
    assert_eq!((&part["name"], &part["texture"]), (&json!("MI_JadeGlass"), &json!("Client/Content/Art/T_Jade.uasset")));
}

#[test]
fn a_file_that_needs_mappings_asks_for_them() {
    let mut profile = sample_profile("unmapped");
    profile.mappings.clear();
    let (viewer, _) = opened(profile);
    let file = File::seen("Client/Content/Art/SM_Bisque.uasset");
    let wanted = "Choose the property mappings (.usmap) for this version in the game’s settings";
    assert_eq!(viewer.model(&file).unwrap_err().to_string(), wanted);
    let json = viewer.library.asset(&file, |reader, path| reader.json(path));
    assert_eq!(json.unwrap_err().to_string(), wanted);
}

#[test]
fn a_plugin_gets_the_numbers_of_a_mesh_behind_their_counts() {
    let (viewer, _) = open_sample("geometry");
    let file = File::seen("Client/Content/Art/SM_Elixir.uasset");
    let model = viewer.library.asset(&file, |reader, path| reader.model(path)).unwrap();
    let packet = viewer.geometry(&file).unwrap();
    let (header, body) = unpack(&packet);
    let count = |name: &str| header[name].as_u64().unwrap() as usize;
    assert_eq!((count("vertices"), count("corners")), (model.positions.len(), model.indices.len()));
    let floats = count("vertices") * (6 + 2 * count("coordinates"));
    assert_eq!(body.len(), 4 * (floats + count("corners")));
    let last = model.indices[model.indices.len() - 1].to_le_bytes();
    assert_eq!((&body[..4], &body[body.len() - 4..]), (&model.positions[0][0].to_le_bytes()[..], &last[..]));
    assert_eq!(header["parts"][0]["first"], 0);
    let packet = viewer.buffers(&file).unwrap();
    let (header, places) = unpack(&packet);
    assert_eq!(header["meshes"][0]["name"], "SM_Elixir");
    assert_eq!(places, &body[..places.len()]);
}

#[test]
fn a_level_of_a_texture_is_as_the_game_stores_it() {
    let levels = [16, 8].map(|side: usize| (side as u32, Bulk::Inline(vec![side as u8; side * side])));
    let data = texture(false, None, &levels, false, header_len(1));
    let (uasset, uexp) = package(&[Export { class: -1, outer: 0, name: "T_Skin", flags: 0, data }], 1, 522, None);
    let viewer = open_files("level", "ue4", vec![("Game/T.uasset", uasset), ("Game/T.uexp", uexp)]);
    let file = File::seen("Game/T.uasset");
    let packet = viewer.level(&file, 1).unwrap();
    let (header, bytes) = unpack(&packet);
    assert_eq!((&header["width"], &header["count"], &header["resident"]), (&json!(8), &json!(2), &json!(0)));
    assert_eq!((bytes, header["bottomUp"].as_bool()), (&[8; 64][..], Some(false)));
    let picture = viewer.picture(&file, Some(1)).unwrap();
    assert_eq!(unpack(&picture).0["width"], 8);
    assert!(viewer.level(&file, 2).is_err() && viewer.picture(&file, Some(2)).is_err());
}

#[test]
fn a_model_wears_the_colour_texture_that_its_material_names() {
    let (viewer, _) = open_sample("look");
    let look = |name| viewer.library.game().reader().look(name);
    let jade = look("/Game/Art/MI_JadeGlass");
    assert_eq!((jade.texture.as_deref(), jade.coverage), (Some("Client/Content/Art/T_Jade.uasset"), Coverage::Solid));
    assert_eq!(look("/Game/Art/M_Glass"), Look::default());
}

#[test]
fn a_material_gives_its_parent_and_each_parameter() {
    let (viewer, _) = open_sample("material");
    let read = json(viewer.material(&File::seen("Client/Content/Art/MI_JadeGlass.uasset")).unwrap());
    // The sample does not hold the parent.
    assert_eq!(read["parent"], json!({ "name": "/Game/Art/M_Glass", "path": null }));
    let jade = json!({ "name": "/Game/Art/T_Jade", "path": "Client/Content/Art/T_Jade.uasset" });
    assert_eq!(read["textures"][0], json!({ "name": "BaseColor", "texture": jade }));
    assert_eq!((&read["textures"][1]["name"], &read["numbers"][0]["name"]), (&json!("Detail"), &json!("Roughness")));
    let tint = &read["colours"][0];
    assert_eq!((&tint["name"], &tint["colour"][3], &tint["stated"][3]), (&json!("Tint"), &json!(255), &json!("1")));
}

#[test]
fn a_package_uses_each_other_package_once_and_not_the_engine() {
    let (viewer, _) = open_sample("uses");
    let uses = viewer.uses(&File::seen("Client/Content/Data/DA_Elixir.uasset")).unwrap();
    let uses = uses.iter().map(|held| (json(&held.link.name), json(&held.class)));
    let texture = |name: &str| (json!(name), json!("Texture2D"));
    assert!(uses.eq([texture("/Game/Art/T_Jade"), texture("/Game/Art/T_Lagoon")]));
}

#[test]
fn properties_are_given_a_level_at_a_time_and_found_at_any() {
    let (viewer, _) = open_sample("properties");
    let file = File::seen("Client/Content/Data/DA_Elixir.uasset");
    let nodes = |parent, text| viewer.nodes(&file, parent, text, 0, 80).unwrap();
    let objects = nodes(None, "");
    assert_eq!(
        (objects.count, &*objects.nodes[0].name, &*objects.nodes[0].value),
        (1, "DA_Elixir", "VesselDefinition")
    );

    let held = nodes(Some(objects.nodes[0].id), "");
    let shown: Vec<_> =
        held.nodes.iter().map(|node| (&*node.name, &*node.value, json(node.sort), node.nested)).collect();
    let expected = [
        ("DisplayName", "Jade elixir", "text", false),
        ("Vessel", "/Game/Art/SM_Elixir.SM_Elixir", "link", false),
        ("bTransparent", "true", "flag", false),
        ("Capacity", "0.75", "number", false),
        ("Size", "X 18.2, Y 18.2, Z 49", "number", false),
        ("Layers", "2", "list", true),
        ("Tags", "3", "list", true),
    ];
    assert_eq!(shown, expected.map(|(name, value, sort, nested)| (name, value, json!(sort), nested)));
    assert_eq!(held.nodes[1].path.as_deref(), Some("Client/Content/Art/SM_Elixir.uasset"));

    let found = nodes(None, "thickNESS");
    assert_eq!((found.count, &*found.nodes[1].value), (2, "1.25"));
    assert_eq!(found.nodes[1].trail, ["DA_Elixir", "Layers", "[1]"]);
    assert_eq!(viewer.nodes(&file, None, "thickness", 1, 80).unwrap().nodes.len(), 1);
}

#[test]
fn a_data_table_has_a_column_for_each_property_any_row_states() {
    let (viewer, _) = open_sample("table");
    let file = File::seen("Client/Content/Data/DT_Glazes.uasset");
    let table = viewer.table(&file).unwrap();
    let columns = ["DisplayName", "Texture", "Colour", "FiringTemperature", "Gloss"];
    assert_eq!((table.columns, table.count), (columns.map(String::from).into(), 15));

    let rows = viewer.rows(&file, "", 3, 2).unwrap();
    assert_eq!((rows.count, rows.rows.len(), &*rows.rows[0].name), (15, 2, "Garnet"));
    let cells = &rows.rows[0].cells;
    assert_eq!(cells[1].as_ref().unwrap().path.as_deref(), Some("Client/Content/Art/T_Garnet.uasset"));
    assert_eq!(cells[2].as_ref().map(|cell| json(cell.sort)), Some(json("colour")));
    assert!(cells.get(4).is_none_or(Option::is_none), "this row states no gloss");
    assert_eq!(viewer.rows(&file, "coral GLAZE", 0, 80).unwrap().rows[0].name, "Coral");
}

#[test]
fn a_text_is_read_whole_and_the_bytes_of_each_part_by_range() {
    let (viewer, _) = open_sample("text");
    let packet = viewer.text(&File::seen("Client/Config/DefaultGame.ini")).unwrap();
    let (header, text) = unpack(&packet);
    assert_eq!(header["encoding"], "UTF-8");
    assert!(text.starts_with(b"; Settings") && text.ends_with(b"False\n"));

    let file = File::seen("Client/Content/Art/T_Jade.uasset");
    let bytes = |part, offset, length| viewer.bytes(&file, part, offset, length).unwrap();
    assert_eq!(bytes("", 0, 4), 0x9e2a_83c1_u32.to_le_bytes());
    let size = viewer.about(&file).unwrap().parts[1].size;
    assert_eq!(bytes(".uexp", size - 4, 99), 0x9e2a_83c1_u32.to_le_bytes());
    assert!(bytes(".uexp", size + 1, 99).is_empty());
}

#[test]
fn bytes_are_found_as_text_in_either_width_and_as_digits_across_ranges() {
    let mut held = vec![0; (1 << 20) - 3];
    held.extend(b"Across");
    held.extend("Wide".encode_utf16().flat_map(u16::to_le_bytes));
    let viewer = open_files("find", "stock", vec![("Game/A.bin", held)]);
    let find = |text, from| viewer.find(&File::seen("Game/A.bin"), "", text, from).map_err(|error| error.to_string());
    let across = (1 << 20) - 3;
    assert_eq!(find("aCROSS", 0), Ok(Some((across, 6))));
    assert_eq!(find("across", across + 1), Ok(None));
    assert_eq!(find("wide", 0), Ok(Some((across + 6, 8))));
    assert_eq!(find("0x72 6f", 9), Ok(Some((across + 2, 2))));
    // Digits are the bytes themselves: `a` is not `A`.
    assert_eq!(find("0x61", 0), Ok(None));
    assert_eq!(find("0x41", 0), Ok(Some((across, 1))));
    assert_eq!(find("0x7", 0), Err("Use two hexadecimal digits a byte.".into()));
}
