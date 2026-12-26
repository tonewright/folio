use std::path::Path;
use tessitura_encode::{encode, Quality, Target};
use urtext_unreal_fixtures::{container, five_mappings, header_len, package, pak, texture, Bulk, Export, File, Shelving};
pub fn generate(dir: &Path) {
    let mut files = Vec::new();
    for (i, name) in [
        "Jade",
        "Amber",
        "Orchid",
        "Garnet",
        "Porcelain",
        "Lagoon",
        "Coral",
        "Sapphire",
        "Iris",
        "Celadon",
        "Rose",
        "Moon",
        "Cobalt",
        "Sand",
        "Fern",
    ]
    .iter()
    .enumerate()
    {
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
                let rgb = if w > 0.92 {
                    [253., 216., 146.]
                } else {
                    [
                        [35., 195., 176.],
                        [232., 124., 60.],
                        [177., 106., 242.],
                        [207., 63., 85.],
                        [162., 185., 215.],
                        [20., 126., 179.],
                        [255., 134., 114.],
                        [76., 93., 222.],
                        [212., 149., 249.],
                        [155., 214., 182.],
                        [233., 119., 164.],
                        [188., 207., 237.],
                        [90., 163., 222.],
                        [251., 198., 139.],
                        [111., 189., 125.],
                    ][i]
                        .map(|c| c * t)
                };
                rgba.extend(rgb.map(|v| v as u8));
                rgba.push(255);
            }
        }
        let img = tessitura::Image {
            width: 64,
            height: 64,
            rgba,
        };
        let pixels = encode(&img, Target::for_image(tessitura::Format::Bc7, Quality::Basic, &img))
            .unwrap()
            .level;
        let data = texture(false, None, &[(64, Bulk::Inline(pixels))], false, header_len(1));
        let (asset, exp) = package(
            &[Export {
                class: -1,
                outer: 0,
                name: "T_Skin",
                flags: 0,
                data,
            }],
            1,
            522,
            None,
        );
        for (ext, data) in [("uasset", asset), ("uexp", exp)] {
            files.push(File {
                path: Box::leak(format!("Client/Content/Art/T_{name}.{ext}").into_boxed_str()),
                data,
                compressed: false,
                encrypted: None,
            })
        }
    }
    let chunks = crate::bottle::bottle();
    let (toc, mut data) = container(
        &chunks,
        &Shelving {
            version: 3,
            ..Default::default()
        },
    );
    for (name, bytes) in [
        ("Art.pak", pak(&files, false, None).bytes),
        ("Study.utoc", toc),
        ("Study.ucas", data.remove(0)),
        ("Study.usmap", five_mappings().bytes()),
    ] {
        std::fs::write(dir.join(name), bytes).unwrap()
    }
}
