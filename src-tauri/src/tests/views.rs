// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Each view of a file.

use super::*;
use crate::document::Sort;
use crate::views::look::{Coverage, Look};
use scena_wire::Format;
use serde_json::{json, Value};

fn json(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap()
}

#[test]
fn a_file_has_the_views_that_its_kind_and_content_allow() {
    use View::*;
    let (library, _) = open_sample("about");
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
        let about = library.about(&seen(&format!("Client/{path}"))).unwrap();
        assert_eq!((about.kind, about.views, about.problem), (kind, views, None), "{path}");
    }
    let asset = library.about(&seen("Client/Content/Data/DA_Elixir.uasset")).unwrap();
    assert_eq!(asset.class.as_deref(), Some("VesselDefinition"));
    assert_eq!(asset.parts.iter().map(|part| &*part.name).collect::<Vec<_>>(), [".uasset", ".uexp"]);
}

#[test]
fn a_package_that_cannot_be_read_still_shows_its_bytes_and_says_why() {
    let library = open_files("damaged", Engine::Stock, vec![("Game/A.uasset", vec![1; 64])]);
    let about = library.about(&seen("Game/A.uasset")).unwrap();
    assert_eq!((about.kind, about.views), (Kind::Package, vec![View::Bytes]));
    assert!(about.problem.is_some());
}

#[test]
fn a_texture_shows_its_largest_level_that_fits() {
    let levels = [512, 128].map(|side: usize| (side as u32, Bulk::Inline(vec![0; side * side])));
    let data = texture(false, None, &levels, false, header_len(1));
    let export = Export { class: -1, outer: 0, name: "T_Skin", flags: 0, data };
    let (uasset, uexp) = package(&[export], 1, 522, None);
    let library = open_files("levels", Engine::Ue4, vec![("Game/T.uasset", uasset), ("Game/T.uexp", uexp)]);
    let file = seen("Game/T.uasset");
    let (packet, small) = (library.picture(&file).unwrap(), library.thumbnail(&file).unwrap());
    let ((header, pixels), (small, _)) = (unpack(&packet), unpack(&small));
    assert_eq!((&header["width"], &header["full"], pixels.len()), (&json!(512), &json!([512, 512]), 512 * 512 * 4));
    assert_eq!((&small["width"], &small["kind"]), (&json!(128), &json!("texture")));
}

#[test]
fn a_thumbnail_is_a_picture_only_for_a_texture() {
    let (library, _) = open_sample("thumbnail");
    for (path, kind, bytes) in [
        ("Content/Art/T_Amber.uasset", "texture", 64 * 64 * 4),
        ("Content/Art/SM_Elixir.uasset", "mesh", 0),
        ("Config/DefaultGame.ini", "text", 0),
    ] {
        let packet = library.thumbnail(&seen(&format!("Client/{path}"))).unwrap();
        let (header, body) = unpack(&packet);
        assert_eq!((header["kind"].as_str().unwrap(), body.len()), (kind, bytes), "{path}");
    }
}

#[test]
fn a_model_is_a_payload_with_its_counts() {
    let (library, _) = open_sample("model");
    let packet = library.model(&seen("Client/Content/Art/SM_Elixir.uasset")).unwrap();
    let (header, payload) = unpack(&packet);
    assert_eq!((&header["triangles"], &header["bones"]), (&json!(21_760), &json!(0)));
    assert!(!payload.is_empty());
}

#[test]
fn a_material_shows_as_its_colour_texture_in_the_form_the_gpu_reads() {
    let (library, _) = open_sample("look");
    let look = library.look("/Game/Art/MI_JadeGlass");
    assert_eq!((look.texture.as_deref(), look.coverage), (Some("Client/Content/Art/T_Jade.uasset"), Coverage::Solid));
    assert_eq!(library.look("/Game/Art/M_Glass"), Look::default());
    let pixels = library.pixels(&look.texture.unwrap()).unwrap();
    let sizes = (0..pixels.levels).map(|level| pixels.format.bytes(pixels.width >> level, pixels.height >> level));
    assert_eq!(pixels.bytes.len() as u64, sizes.sum::<u64>());
    assert!(pixels.format != Format::Rgba8 && pixels.srgb);
}

#[test]
fn a_material_gives_its_parent_and_each_parameter() {
    let (library, _) = open_sample("material");
    let read = json(library.material(&seen("Client/Content/Art/MI_JadeGlass.uasset")).unwrap());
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
    let (library, _) = open_sample("uses");
    let uses = library.uses(&seen("Client/Content/Data/DA_Elixir.uasset")).unwrap();
    let uses = uses.iter().map(|held| (json(&held.link.name), json(&held.class)));
    let texture = |name: &str| (json!(name), json!("Texture2D"));
    assert!(uses.eq([texture("/Game/Art/T_Jade"), texture("/Game/Art/T_Lagoon")]));
}

#[test]
fn properties_are_given_a_level_at_a_time_and_found_at_any() {
    let (library, _) = open_sample("properties");
    let file = seen("Client/Content/Data/DA_Elixir.uasset");
    let nodes = |parent, text| library.nodes(&file, parent, text, 0, 80).unwrap();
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
    assert_eq!(library.nodes(&file, None, "thickness", 1, 80).unwrap().nodes.len(), 1);
}

#[test]
fn a_data_table_has_a_column_for_each_property_any_row_states() {
    let (library, _) = open_sample("table");
    let file = seen("Client/Content/Data/DT_Glazes.uasset");
    let table = library.table(&file).unwrap();
    let columns = ["DisplayName", "Texture", "Colour", "FiringTemperature", "Gloss"];
    assert_eq!((table.columns, table.count), (columns.map(String::from).into(), 15));

    let rows = library.rows(&file, "", 3, 2).unwrap();
    assert_eq!((rows.count, rows.rows.len(), &*rows.rows[0].name), (15, 2, "Garnet"));
    let cells = &rows.rows[0].cells;
    assert_eq!(cells[1].as_ref().unwrap().path.as_deref(), Some("Client/Content/Art/T_Garnet.uasset"));
    assert_eq!(cells[2].as_ref().map(|cell| cell.sort), Some(Sort::Colour));
    assert!(cells.get(4).is_none_or(Option::is_none), "this row states no gloss");
    assert_eq!(library.rows(&file, "coral GLAZE", 0, 80).unwrap().rows[0].name, "Coral");
}

#[test]
fn a_text_is_read_whole_and_the_bytes_of_each_part_by_range() {
    let (library, _) = open_sample("text");
    let packet = library.text(&seen("Client/Config/DefaultGame.ini")).unwrap();
    let (header, text) = unpack(&packet);
    assert_eq!(header["encoding"], "UTF-8");
    assert!(text.starts_with(b"; Settings") && text.ends_with(b"False\n"));

    let file = seen("Client/Content/Art/T_Jade.uasset");
    let bytes = |part, offset, length| library.bytes(&file, part, offset, length).unwrap();
    assert_eq!(bytes("", 0, 4), 0x9e2a_83c1_u32.to_le_bytes());
    let size = library.about(&file).unwrap().parts[1].size;
    assert_eq!(bytes(".uexp", size - 4, 99), 0x9e2a_83c1_u32.to_le_bytes());
    assert!(bytes(".uexp", size + 1, 99).is_empty());
}

#[test]
fn bytes_are_found_as_text_in_either_width_and_as_digits_across_ranges() {
    let mut held = vec![0; (1 << 20) - 3];
    held.extend(b"Across");
    held.extend("Wide".encode_utf16().flat_map(u16::to_le_bytes));
    let library = open_files("find", Engine::Stock, vec![("Game/A.bin", held)]);
    let find = |text, from| library.find(&seen("Game/A.bin"), "", text, from).map_err(|error| error.to_string());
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
