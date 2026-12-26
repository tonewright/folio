// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The sample's static mesh.

use urtext_ids::PackageId;
use urtext_unreal_fixtures::{
    listing, scripts, shown, Bundle, Cooked, Engine, Held, StillBuffers, StillMesh, FIVE_NAMES, STILL_CLASS,
};

fn words(out: &mut Vec<u8>, values: &[u32]) {
    out.extend(values.iter().flat_map(|v| v.to_le_bytes()));
}

/// Returns the chunks of a container holding a fluted vessel with a stopper. Urtext's fixture supplies the UE4 package and
/// its section, and only the geometry of its first level of detail is replaced.
pub fn vessel() -> Vec<Cooked> {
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
    let (mut positions, mut axes, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..profile.len() {
        for j in 0..sides {
            let a = std::f32::consts::TAU * j as f32 / sides as f32;
            positions.extend(point(i, a).into_iter().flat_map(f32::to_le_bytes));
            let (r, l) = (point(i, a + 0.001), point(i, a - 0.001));
            let (u, d) = (point((i + 1).min(profile.len() - 1), a), point(i.saturating_sub(1), a));
            let (x, y, z) = (r[0] - l[0], r[1] - l[1], u[2] - d[2]);
            let n = [y * z, -x * z, x * (u[1] - d[1]) - y * (u[0] - d[0])];
            for v in [[x, y, 0.], n] {
                let length = v[0].hypot(v[1]).hypot(v[2]).max(1e-10);
                axes.extend(v.map(|f| (127. * f / length).round() as i8 as u8));
                axes.push(127);
            }
            if i + 1 < profile.len() {
                let k = i * sides + j;
                let b = i * sides + (j + 1) % sides;
                indices.extend(
                    [k, b, b + sides, k, b + sides, k + sides].map(|v| v as u16).into_iter().flat_map(u16::to_le_bytes),
                );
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
    buffers.resize(buffers.len() + n as usize * 4, 0);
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
    assert_eq!(&data[section + 8..section + 12], &1u32.to_le_bytes());
    data[section + 8..section + 12].copy_from_slice(&(indices.len() as u32 / 6).to_le_bytes());
    data[section + 16..section + 20].copy_from_slice(&(n - 1).to_le_bytes());
    data.splice(at..at + original.len(), buffers);
    let path = "/Game/Art/SM_Elixir";
    let mesh = Bundle {
        engine: Engine::Four,
        path,
        names: FIVE_NAMES.to_vec(),
        flags: 0x2000,
        imports: vec![Held::Nothing],
        exports: vec![shown("SM_Elixir", STILL_CLASS, data)],
        ..Bundle::default()
    };
    let id = PackageId::of(path).0;
    let (_, names, load) = scripts(&["/Script/Engine", STILL_CLASS]);
    vec![
        Cooked::of(id, 2, Some("Client/Content/Art/SM_Elixir.uasset"), mesh.bytes()),
        Cooked::of(77, 10, None, listing(2, &[(id, &[])])),
        Cooked::of(0, 7, None, load),
        Cooked::of(0, 8, None, names),
    ]
}
