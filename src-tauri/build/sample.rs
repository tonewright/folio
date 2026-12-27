// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Writes the sample library: patterns as BC7 textures and what is made with them in a pak, a patch over it, and a vessel
//! without a glaze in an IoStore container.

use crate::{study, vessel};
use std::path::Path;
use tessitura_encode::{encode, Quality, Target};
use urtext_unreal_fixtures::{
    container, five_mappings, header_len, package, pak_deleting, texture, Bulk, Export, File, Shelving,
};

/// Each glaze: its name and its colour in sRGB.
pub const GLAZES: [(&str, [f32; 3]); 15] = [
    ("Jade", [35., 195., 176.]),
    ("Amber", [232., 124., 60.]),
    ("Orchid", [177., 106., 242.]),
    ("Garnet", [207., 63., 85.]),
    ("Porcelain", [162., 185., 215.]),
    ("Lagoon", [20., 126., 179.]),
    ("Coral", [255., 134., 114.]),
    ("Sapphire", [76., 93., 222.]),
    ("Iris", [212., 149., 249.]),
    ("Celadon", [155., 214., 182.]),
    ("Rose", [233., 119., 164.]),
    ("Moon", [188., 207., 237.]),
    ("Cobalt", [90., 163., 222.]),
    ("Sand", [251., 198., 139.]),
    ("Fern", [111., 189., 125.]),
];

/// Writes the sample's archives and mappings to `dir`.
pub fn generate(dir: &Path) {
    let glaze = |at: usize, colour| packed(&format!("Client/Content/Art/T_{}", GLAZES[at].0), pattern(at, colour));
    let mut files: Vec<File> = (0..GLAZES.len()).flat_map(|at| glaze(at, GLAZES[at].1)).collect();
    files.extend(packed("Client/Content/Art/MI_JadeGlass", study::material()));
    files.extend(packed("Client/Content/Art/SM_Elixir", vessel::glazed()));
    files.extend(packed("Client/Content/Data/DT_Glazes", study::table()));
    files.extend(packed("Client/Content/Data/DA_Elixir", study::asset()));
    files.push(file("Client/Content/Data/kiln.bytes".into(), study::bytes()));
    files.push(file("Client/Content/Data/glazes.json".into(), study::json().into()));
    files.push(file("Client/Config/DefaultGame.ini".into(), study::INI.into()));
    files.push(file("Client/Config/Draft.ini".into(), "[Draft]\nKeep=False\n".into()));
    let patch = glaze(0, [70., 205., 120.]);

    let chunks = vessel::unglazed();
    let (toc, mut data) = container(&chunks, &Shelving { version: 3, ..Default::default() });
    for (name, bytes) in [
        ("Art.pak", pak_deleting(&files, &[], false, None).bytes),
        ("Art_P.pak", pak_deleting(&patch, &["Client/Config/Draft.ini"], false, None).bytes),
        ("Study.utoc", toc),
        ("Study.ucas", data.remove(0)),
        ("Study.usmap", five_mappings().bytes()),
    ] {
        std::fs::write(dir.join(name), bytes).unwrap()
    }
}

/// The path of a [`File`] is static, and this program ends before that would matter.
fn file(path: String, data: Vec<u8>) -> File {
    File { path: Box::leak(path.into_boxed_str()), data, compressed: false, encrypted: None }
}

/// Returns the two files of a package at `path`.
fn packed(path: &str, (asset, exp): (Vec<u8>, Vec<u8>)) -> [File; 2] {
    [file(format!("{path}.uasset"), asset), file(format!("{path}.uexp"), exp)]
}

/// Returns a texture with pattern `i` in `colour`.
fn pattern(i: usize, colour: [f32; 3]) -> (Vec<u8>, Vec<u8>) {
    let mut rgba = vec![];
    for y in 0..64 {
        for x in 0..64 {
            let u = (x as f32 - 31.5) / 32.;
            let v = (y as f32 - 31.5) / 32.;
            let a = v.atan2(u);
            let r = u.hypot(v);
            let k = i as f32;
            let wave = match i % 5 {
                0 => r * 21. + (a * (6. + k) + r * 7.).cos() * 2.,
                1 => a * (5. + k) + r * 13. + (r * 20.).sin() * 1.8,
                2 => (u * 12.).cos() * (v * 12.).sin() * 3. + r * 5.,
                3 => r * 16. + (a * (8. + k)).cos() * 3.,
                _ => (u * 11. + (v * 10.).sin()).sin() * 2. + (v * 11. + (u * 10.).cos()).cos() * 1.7,
            };
            let w = wave.sin();
            let t = 0.56 + 0.28 * w + 0.14 * (r * 55. - a * 5.).cos();
            let rgb = if w > 0.92 { [253., 216., 146.] } else { colour.map(|c| c * t) };
            rgba.extend(rgb.map(|v| v as u8));
            rgba.push(255);
        }
    }
    let img = tessitura::Image { width: 64, height: 64, rgba };
    let pixels = encode(&img, Target::for_image(tessitura::Format::Bc7, Quality::Basic, &img)).unwrap().level;
    let data = texture(false, None, &[(64, Bulk::Inline(pixels))], false, header_len(1));
    package(&[Export { class: -1, outer: 0, name: "T_Skin", flags: 0, data }], 1, 522, None)
}
