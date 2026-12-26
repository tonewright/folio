// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What the sample makes of its glazes: a material, a data table, a data asset and files that are no packages.

use crate::sample::GLAZES;
use urtext_unreal_fixtures::{package_of, Export, Import, Tagged, W};

pub const INI: &str = "\
; Settings of the sample library
[/Script/EngineSettings.GeneralProjectSettings]
ProjectName=Glass study
ProjectVersion=1.2.0

[/Script/Engine.Engine]
bSmoothFrameRate=False
";

const NAMES: [&str; 45] = [
    "None",
    "Package",
    "ArrayProperty",
    "BoolProperty",
    "FloatProperty",
    "IntProperty",
    "MapProperty",
    "NameProperty",
    "ObjectProperty",
    "SoftObjectProperty",
    "StrProperty",
    "StructProperty",
    "DataTable",
    "DT_Glazes",
    "RowStruct",
    "DisplayName",
    "Texture",
    "FiringTemperature",
    "Gloss",
    "Colour",
    "LinearColor",
    "MaterialInstanceConstant",
    "MI_JadeGlass",
    "Parent",
    "/Game/Art/M_Glass",
    "M_Glass",
    "Material",
    "/Game/Art/T_Jade",
    "T_Jade",
    "/Game/Art/T_Lagoon",
    "T_Lagoon",
    "Texture2D",
    "ParameterInfo",
    "MaterialParameterInfo",
    "Name",
    "ParameterValue",
    "TextureParameterValues",
    "TextureParameterValue",
    "ScalarParameterValues",
    "ScalarParameterValue",
    "VectorParameterValues",
    "VectorParameterValue",
    "VesselDefinition",
    "DA_Elixir",
    "Vessel",
];
const MORE: [&str; 22] = [
    "/Game/Art/SM_Elixir.SM_Elixir",
    "Layers",
    "VesselLayer",
    "Glaze",
    "Thickness",
    "bTransparent",
    "Capacity",
    "Notes",
    "BaseColor",
    "Detail",
    "Tint",
    "Roughness",
    "Refraction",
    "Glow",
    "Size",
    "Vector",
    "Tags",
    "Glass",
    "Hand blown",
    "Study",
    "Stock",
    "Kiln",
];

/// Writes the properties of one package, whose names are [`NAMES`], [`MORE`] and those given.
struct Writer {
    names: Vec<&'static str>,
}

impl Writer {
    fn new(names: impl IntoIterator<Item = &'static str>) -> Self {
        Self { names: NAMES.into_iter().chain(MORE).chain(names).collect() }
    }

    fn tags(&self) -> Tagged<'_> {
        Tagged(&self.names)
    }

    fn int(&self, w: &mut W, name: &str, value: i32) {
        self.tags().head(w, name, "IntProperty", 4, None);
        w.i32(value);
    }

    fn float(&self, w: &mut W, name: &str, value: f32) {
        self.tags().head(w, name, "FloatProperty", 4, None);
        w.f32(value);
    }

    fn name(&self, w: &mut W, name: &str, value: &str) {
        self.tags().head(w, name, "NameProperty", 8, None);
        self.tags().name(w, value);
    }

    fn string(&self, w: &mut W, name: &str, value: &str) {
        self.tags().head(w, name, "StrProperty", 4 + value.len() + 1, None);
        w.fstring(value);
    }

    fn object(&self, w: &mut W, name: &str, reference: i32) {
        self.tags().head(w, name, "ObjectProperty", 4, None);
        w.i32(reference);
    }

    fn soft(&self, w: &mut W, name: &str, path: &str) {
        self.tags().head(w, name, "SoftObjectProperty", 12, None);
        self.tags().name(w, path);
        w.i32(0);
    }

    fn numbers(&self, w: &mut W, name: &str, kind: &str, held: &[f32]) {
        let bytes: Vec<_> = held.iter().flat_map(|n| n.to_le_bytes()).collect();
        self.tags().structure(w, name, kind, &bytes);
    }

    fn end(&self, w: &mut W) {
        self.tags().name(w, "None");
    }

    /// Writes an array of structs, each by `element` from a value of `held`.
    fn list<T>(&self, w: &mut W, name: &str, kind: &str, held: &[T], element: impl Fn(&mut W, &T)) {
        let mut elements = W::default();
        for value in held {
            element(&mut elements, value);
            self.end(&mut elements);
        }
        self.tags().structures(w, name, kind, held.len(), &elements.0);
    }

    /// Returns the package of one object, of the class that the last of `imports` names.
    fn package(&self, imports: &[Import], name: &'static str, data: W) -> (Vec<u8>, Vec<u8>) {
        let class = -(imports.len() as i32);
        package_of(&self.names, imports, &[Export { class, outer: 0, name, flags: 0, data: data.0 }], 1, 522, None)
    }
}

fn import(class: &'static str, outer: i32, name: &'static str) -> Import {
    Import { class, outer, name }
}

fn linear(colour: [f32; 3]) -> [f32; 4] {
    let [r, g, b] = colour.map(|c| (c / 255.).powf(2.2));
    [r, g, b, 1.]
}

/// Returns a material instance that wears two glazes.
pub fn material() -> (Vec<u8>, Vec<u8>) {
    let p = Writer::new([]);
    let mut w = W::default();
    p.object(&mut w, "Parent", -2);
    let info = |w: &mut W, name: &str| {
        let mut info = W::default();
        p.name(&mut info, "Name", name);
        p.end(&mut info);
        p.tags().structure(w, "ParameterInfo", "MaterialParameterInfo", &info.0);
    };
    let scalars = [("Roughness", 0.18), ("Refraction", 1.33)];
    p.list(&mut w, "ScalarParameterValues", "ScalarParameterValue", &scalars, |w, (name, value)| {
        info(w, name);
        p.float(w, "ParameterValue", *value);
    });
    let colours = [("Tint", linear(GLAZES[0].1)), ("Glow", [0.02, 0.35, 0.3, 0.5])];
    p.list(&mut w, "VectorParameterValues", "VectorParameterValue", &colours, |w, (name, value)| {
        info(w, name);
        p.numbers(w, "ParameterValue", "LinearColor", value);
    });
    let textures = [("BaseColor", -4), ("Detail", -6)];
    p.list(&mut w, "TextureParameterValues", "TextureParameterValue", &textures, |w, (name, value)| {
        info(w, name);
        p.object(w, "ParameterValue", *value);
    });
    p.end(&mut w);
    w.i32(0);
    let imports = [
        import("Package", 0, "/Game/Art/M_Glass"),
        import("Material", -1, "M_Glass"),
        import("Package", 0, "/Game/Art/T_Jade"),
        import("Texture2D", -3, "T_Jade"),
        import("Package", 0, "/Game/Art/T_Lagoon"),
        import("Texture2D", -5, "T_Lagoon"),
        import("None", 0, "MaterialInstanceConstant"),
    ];
    p.package(&imports, "MI_JadeGlass", w)
}

/// Returns a data table with a row for each glaze.
pub fn table() -> (Vec<u8>, Vec<u8>) {
    let path = |name: &str| -> &'static str { format!("/Game/Art/T_{name}.T_{name}").leak() };
    let p = Writer::new(GLAZES.iter().flat_map(|&(name, _)| [name, path(name)]));
    let mut w = W::default();
    p.object(&mut w, "RowStruct", 0);
    p.end(&mut w);
    w.i32(0).i32(GLAZES.len() as i32);
    for (i, &(name, colour)) in GLAZES.iter().enumerate() {
        p.tags().name(&mut w, name);
        p.string(&mut w, "DisplayName", &format!("{name} glaze"));
        p.soft(&mut w, "Texture", path(name));
        p.numbers(&mut w, "Colour", "LinearColor", &linear(colour));
        p.int(&mut w, "FiringTemperature", 1180 + (i as i32 * 37) % 110);
        if i % 4 != 3 {
            p.float(&mut w, "Gloss", 0.25 + (i * 7 % 10) as f32 / 16.);
        }
        p.end(&mut w);
    }
    p.package(&[import("None", 0, "DataTable")], "DT_Glazes", w)
}

/// Returns a data asset with values inside others.
pub fn asset() -> (Vec<u8>, Vec<u8>) {
    let p = Writer::new([]);
    let mut w = W::default();
    p.string(&mut w, "DisplayName", "Jade elixir");
    p.soft(&mut w, "Vessel", "/Game/Art/SM_Elixir.SM_Elixir");
    p.tags().boolean(&mut w, "bTransparent", true);
    p.float(&mut w, "Capacity", 0.75);
    p.numbers(&mut w, "Size", "Vector", &[18.2, 18.2, 49.]);
    let layers = [(-2, 0.4), (-4, 1.25)];
    p.list(&mut w, "Layers", "VesselLayer", &layers, |w, (glaze, thickness)| {
        p.object(w, "Glaze", *glaze);
        p.float(w, "Thickness", *thickness);
    });
    let mut tags = W::default();
    ["Glass", "Hand blown", "Study"].iter().for_each(|tag| p.tags().name(&mut tags, tag));
    p.tags().array(&mut w, "Tags", "NameProperty", 3, &tags.0);
    p.end(&mut w);
    w.i32(0);
    let imports = [
        import("Package", 0, "/Game/Art/T_Jade"),
        import("Texture2D", -1, "T_Jade"),
        import("Package", 0, "/Game/Art/T_Lagoon"),
        import("Texture2D", -3, "T_Lagoon"),
        import("None", 0, "VesselDefinition"),
    ];
    p.package(&imports, "DA_Elixir", w)
}

pub fn json() -> String {
    let glazes = GLAZES.map(|(name, [r, g, b])| {
        format!("    {{ \"name\": \"{name}\", \"texture\": \"/Game/Art/T_{name}\", \"srgb\": [{r}, {g}, {b}] }}")
    });
    format!("{{\n  \"version\": 3,\n  \"glazes\": [\n{}\n  ]\n}}\n", glazes.join(",\n"))
}

/// Returns records of numbers between names, in no format of the engine's.
pub fn bytes() -> Vec<u8> {
    let mut w = W::default();
    for (i, (name, colour)) in GLAZES.iter().enumerate() {
        w.u32(i as u32).fstring(&format!("/Game/Art/T_{name}"));
        colour.iter().for_each(|channel| _ = w.f32(*channel));
        w.zeros(i % 4 * 4);
    }
    w.0
}
