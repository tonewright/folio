// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The sample's static meshes: a fluted vessel with a stopper, glazed in a pak and unglazed in a container.

use urtext_ids::PackageId;
use urtext_unreal_fixtures::{
    listing, nameless, package_of, scripts, shown, Bundle, Cooked, Engine, Export, Held, Import, StillBuffers,
    StillMesh, STILL_CLASS,
};

/// The names that Urtext's mesh states by their places in this list.
const NAMES: [&str; 8] = ["None", "MI_Hair", "MI_Face", "Root", "Head", "PF_BC7", "PF_DXT1", "Profile"];

fn words(out: &mut Vec<u8>, values: &[u32]) {
    out.extend(values.iter().flat_map(|v| v.to_le_bytes()));
}

/// Writes a number from 0 to 1 as half of a float.
fn half(v: f32) -> [u8; 2] {
    let bits = v.to_bits();
    let exponent = (bits >> 23) as i32 - 112;
    let small = if exponent > 0 { (exponent as u32) << 10 | bits >> 13 & 0x3ff } else { 0 };
    (small as u16).to_le_bytes()
}

/// Goes from 0 to 1 and back, so that a texture meets its own mirror image instead of its other edge.
fn mirrored(v: f32) -> f32 {
    1. - (v.rem_euclid(2.) - 1.).abs()
}

/// Returns the mesh as an export's bytes. Urtext's fixture supplies the UE4 asset and its section, and only the geometry of
/// its first level of detail is replaced. A glazed one wears the material that is the package's first import.
fn mesh(glazed: bool) -> Vec<u8> {
    let mut profile: Vec<(f32, f32, f32)> = vec![
        (-1.28, 0.001, 0.),
        (-1.28, 0.48, 0.),
        (-1.24, 0.55, 0.),
        (-1.19, 0.55, 0.),
        (-1.17, 0.49, 0.),
        (-1.12, 0.53, 0.),
    ];
    for i in 0..=48 {
        let a = -1.05 + i as f32 * 2.35 / 48.;
        profile.push((-0.39 + 0.9 * a.sin(), a.cos(), 0.05 * a.cos()));
    }
    for (z, r) in [
        (0.51, 0.32),
        (0.54, 0.32),
        (0.56, 0.25),
        (0.64, 0.25),
        (0.68, 0.34),
        (0.74, 0.34),
        (0.77, 0.28),
        (0.78, 0.17),
        (0.81, 0.16),
        (0.85, 0.21),
        (1.05, 0.34),
        (1.22, 0.26),
        (1.35, 0.07),
        (1.35, 0.001),
    ] {
        profile.push((z, r, 0.));
    }
    let sides = 160;
    let point = |i: usize, a: f32| {
        let (z, r, flute) = profile[i];
        let r = r * (1. - flute * (1. + (16. * a - 3. * z).cos()));
        [r * a.cos(), r * a.sin(), z]
    };
    let (mut positions, mut axes, mut coordinates, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..profile.len() {
        // The last corner lies on the first, where the texture starts again.
        for j in 0..=sides {
            let a = std::f32::consts::TAU * j as f32 / sides as f32;
            positions.extend(point(i, a).into_iter().flat_map(f32::to_le_bytes));
            coordinates.extend([a * 3. / std::f32::consts::PI, profile[i].0 * 1.6].map(|v| half(mirrored(v))).concat());
            let (r, l) = (point(i, a + 0.001), point(i, a - 0.001));
            let (u, d) = (point((i + 1).min(profile.len() - 1), a), point(i.saturating_sub(1), a));
            let (x, y, z) = (r[0] - l[0], r[1] - l[1], u[2] - d[2]);
            let n = [y * z, -x * z, x * (u[1] - d[1]) - y * (u[0] - d[0])];
            for v in [[x, y, 0.], n] {
                let length = v[0].hypot(v[1]).hypot(v[2]).max(1e-10);
                axes.extend(v.map(|f| (127. * f / length).round() as i8 as u8));
                axes.push(127);
            }
            if i + 1 < profile.len() && j < sides {
                let k = i * (sides + 1) + j;
                let (b, up) = (k + 1, sides + 1);
                indices
                    .extend([k, b + up, b, k, k + up, b + up].map(|v| v as u16).into_iter().flat_map(u16::to_le_bytes));
            }
        }
    }
    let n = (positions.len() / 12) as u32;
    let mut buffers = vec![1, 13];
    words(&mut buffers, &[12, n, 12, n]);
    buffers.extend(positions);
    buffers.extend([1, 0]);
    words(&mut buffers, &[1, n, 0, 0, 8, n]);
    buffers.extend(axes);
    words(&mut buffers, &[4, n]);
    buffers.extend(coordinates);
    buffers.extend([1, 0]);
    words(&mut buffers, &[0, 0]);
    for _ in 0..2 {
        words(&mut buffers, &[0, 1, indices.len() as u32]);
        buffers.extend(&indices);
        words(&mut buffers, &[0]);
    }
    for _ in 0..3 {
        words(&mut buffers, &[0, 0, 1f32.to_bits()])
    }
    let template = StillMesh::plain(None, &[StillBuffers::Inline]);
    let original = template.level_buffers();
    let mut data = template.bytes();
    let at = data.windows(original.len()).position(|w| w == original).unwrap();
    let section = at - 12 - 2 * 36;
    assert_eq!([0, 8].map(|field| data[section + field]), [1, 1], "the fixture's section has another place");
    data[section] = !glazed as u8;
    data[section + 8..section + 12].copy_from_slice(&(indices.len() as u32 / 6).to_le_bytes());
    data[section + 16..section + 20].copy_from_slice(&(n - 1).to_le_bytes());
    data.splice(at..at + original.len(), buffers);
    data
}

/// Returns the two files of the package `/Game/Art/SM_Elixir`, which wears `MI_JadeGlass`.
pub fn glazed() -> (Vec<u8>, Vec<u8>) {
    let mut names = vec!["SM_Elixir"];
    names.extend(NAMES);
    names[2] = "MI_JadeGlass";
    names.extend(["Package", "/Game/Art/MI_JadeGlass", "MaterialInstanceConstant", "Class", "StaticMesh"]);
    let imports = [
        Import { class: "MaterialInstanceConstant", outer: -2, name: "MI_JadeGlass" },
        Import { class: "Package", outer: 0, name: "/Game/Art/MI_JadeGlass" },
        Import { class: "Class", outer: 0, name: "StaticMesh" },
    ];
    // This package names its properties. The mesh has none, so the name that ends them stands alone.
    let mut data = [1u32.to_le_bytes(), [0; 4]].concat();
    data.extend(&mesh(true)[nameless(&[(0, true)]).len()..]);
    package_of(&names, &imports, &[Export { class: -3, outer: 0, name: "SM_Elixir", flags: 0, data }], 1, 522, None)
}

/// Returns the chunks of a container that holds the package `/Game/Art/SM_Bisque`, which wears no material.
pub fn unglazed() -> Vec<Cooked> {
    let path = "/Game/Art/SM_Bisque";
    let unglazed = Bundle {
        engine: Engine::Four,
        path,
        names: NAMES.to_vec(),
        flags: 0x2000,
        imports: vec![Held::Nothing],
        exports: vec![shown("SM_Bisque", STILL_CLASS, mesh(false))],
        ..Bundle::default()
    };
    let id = PackageId::of(path).0;
    let (_, names, load) = scripts(&["/Script/Engine", STILL_CLASS]);
    vec![
        Cooked::of(id, 2, Some("Client/Content/Art/SM_Bisque.uasset"), unglazed.bytes()),
        Cooked::of(77, 10, None, listing(2, &[(id, &[])])),
        Cooked::of(0, 7, None, load),
        Cooked::of(0, 8, None, names),
    ]
}
