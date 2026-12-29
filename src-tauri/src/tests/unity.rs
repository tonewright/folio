// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Games made with Unity: a hat of three bones with a pin, in an asset bundle that Urtext's fixtures write.

use super::extract::{below, front, held, run, DDS, PNG};
use super::*;
use crate::assets::model::Model;
use crate::extract::{measure, Pick};
use inlay::Parsed;
use serde_json::{json, Value};
use std::path::Path;
use urtext_unity_fixtures::{
    bundle, clip_layout, scrambled, skinned_renderer, tables, Archive, MadeClip, MadeCurve, MadeMaterial, MadeMesh,
    MadeTexture, Serialized, Typed, MODEL,
};

/// The layouts of the objects of a scene, with the fields that Folio reads. `string` and `PPtr` stand for all that is in them.
const SCENE: &str = "1 f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1 GameObject
  m_Component: vector
    Array: Array, aligned
      size: int
      data: ComponentPair
        component: PPtr<Component>
  m_Name: string
  m_IsActive: bool, aligned
4 f4f4f4f4f4f4f4f4f4f4f4f4f4f4f4f4 Transform
  m_GameObject: PPtr<GameObject>
  m_LocalRotation: Quaternionf
    x: float
    y: float
    z: float
    w: float
  m_LocalPosition: Vector3f
    x: float
    y: float
    z: float
  m_LocalScale: Vector3f
    x: float
    y: float
    z: float
  m_Children: vector
    Array: Array, aligned
      size: int
      data: PPtr<Transform>
  m_Father: PPtr<Transform>
33 21212121212121212121212121212121 MeshFilter
  m_GameObject: PPtr<GameObject>
  m_Mesh: PPtr<Mesh>
23 17171717171717171717171717171717 MeshRenderer
  m_GameObject: PPtr<GameObject>
  m_Enabled: bool, aligned
  m_CastShadows: UInt8, aligned
  m_Materials: vector
    Array: Array, aligned
      size: int
      data: PPtr<Material>
49 31313131313131313131313131313131 TextAsset
  m_Name: string
  m_Script: string
142 8e8e8e8e8e8e8e8e8e8e8e8e8e8e8e8e AssetBundle
  m_Name: string
  m_Container: map
    Array: Array
      size: int
      data: pair
        first: string
        second: AssetInfo
          preloadIndex: int
          preloadSize: int
          asset: PPtr<Object>
  m_RuntimeCompatibility: unsigned int
";

fn layouts() -> String {
    let mut whole = String::new();
    for line in SCENE.lines() {
        let deep = " ".repeat(line.len() - line.trim_start().len());
        whole += &format!("{line}\n");
        if line.ends_with(": string") {
            whole += &format!("{deep}  Array: Array, aligned\n{deep}    size: int\n{deep}    data: char\n");
        } else if line.contains(": PPtr<") {
            whole += &format!("{deep}  m_FileID: int\n{deep}  m_PathID: SInt64\n");
        }
    }
    whole + MODEL + &clip_layout(false)
}

/// An object, written field by field.
#[derive(Default)]
struct Out(Vec<u8>);

impl Out {
    fn text(mut self, text: &str) -> Self {
        self.0.extend((text.len() as u32).to_le_bytes());
        self.0.extend(text.as_bytes());
        self.0.resize(self.0.len().next_multiple_of(4), 0);
        self
    }

    fn numbers(mut self, numbers: &[f32]) -> Self {
        self.0.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
        self
    }

    fn word(mut self, word: u32) -> Self {
        self.0.extend(word.to_le_bytes());
        self
    }

    fn to(mut self, id: i64) -> Self {
        self.0.extend([&[0; 4][..], &id.to_le_bytes()].concat());
        self
    }

    fn all(self, ids: &[i64]) -> Self {
        ids.iter().fold(self.word(ids.len() as u32), |out, &id| out.to(id))
    }
}

fn node(name: &str, active: bool, components: &[i64]) -> Vec<u8> {
    Out::default().all(components).text(name).word(active.into()).0
}

fn transform(owner: i64, at: [f32; 3], children: &[i64], father: i64) -> Vec<u8> {
    let placed = Out::default().to(owner).numbers(&[0., 0., 0., 1.]).numbers(&at).numbers(&[1.; 3]);
    placed.all(children).to(father).0
}

/// A renderer of the object `owner` with one material, which casts shadows in the way `shadows`.
fn mesh_renderer(owner: i64, shadows: u32) -> Vec<u8> {
    Out::default().to(owner).word(1).word(shadows).all(&[21]).0
}

/// One triangle that faces against Z, clockwise as Unity has it, with every vertex on bone 0 if `skinned`.
fn mesh(skinned: bool) -> MadeMesh {
    let corners = [[0f32, 0., 0.], [0., 1., 0.], [1., 0., 0.]];
    // Each buffer begins at a multiple of 16 bytes.
    let mut data: Vec<u8> =
        corners.iter().flat_map(|&[x, y, z]| [x, y, z, 0., 0., -1.].map(f32::to_le_bytes).concat()).collect();
    data.resize(80, 0);
    data.extend(corners.iter().flat_map(|&[x, y, _]| [x, y].map(f32::to_le_bytes).concat()));
    if skinned {
        data.resize(112, 0);
        data.extend([1f32.to_le_bytes(), [0; 4]].concat().repeat(3));
    }
    let none = [0; 4];
    let bones = if skinned { [[2, 0, 0, 1], [2, 4, 10, 1]] } else { [none; 2] };
    let mut channels = vec![[0, 0, 0, 3], [0, 12, 0, 3], none, none, [1, 0, 0, 2]];
    channels.extend([none; 7]);
    channels.extend(bones);
    let identity = std::array::from_fn(|at| f32::from(at % 5 == 0));
    MadeMesh {
        sections: vec![[0, 3, 0, 0, 0, 3]],
        bind_poses: if skinned { vec![identity] } else { Vec::new() },
        bones: if skinned { vec![crc32fast::hash(b"Brim")] } else { Vec::new() },
        indices: [0u16, 1, 2].map(u16::to_le_bytes).concat(),
        vertices: 3,
        channels,
        data,
        ..MadeMesh::default()
    }
}

/// Red below blue.
const PIXELS: [u8; 8] = [255, 0, 0, 255, 0, 0, 255, 255];

fn scene() -> Archive {
    packed("CAB-1", &hat(43, mesh(true)))
}

/// Returns an archive with a file called `cab` and the pixels of its texture.
fn packed(cab: &'static str, file: &Serialized) -> Archive {
    Archive::of(vec![(cab, file.bytes()), ("CAB-1.resS", [&[9; 4][..], &PIXELS].concat())])
}

/// Puts objects in a file, each in place of the one of its number.
fn put(file: &mut Serialized, objects: Vec<(i64, u32, Vec<u8>)>) {
    file.objects.retain(|(id, ..)| objects.iter().all(|(put, ..)| put != id));
    file.objects.extend(objects);
}

/// The hat, whose renderer refers to the mesh numbered `drawn`, and is drawn as `shape`.
fn hat(drawn: i64, shape: MadeMesh) -> Serialized {
    let to = [2.0f32, 0., 0.];
    let key = |time: f32, at: [f32; 3]| (time, [&at[..], &to, &to].concat(), 0, vec![0.; 6]);
    let curve = MadeCurve {
        path: "Brim",
        property: ("", 4),
        keys: vec![key(0., [1., 2., 3.]), key(1., [3., 2., 3.])],
        modes: [2, 2, 4],
    };
    let nod = MadeClip { legacy: true, curves: vec![(3, curve)], ..MadeClip::default() };
    let wool = MadeMaterial { queue: 2450, textures: vec![("_MainTex", 28, [1., 1., 0., 0.])], ..Default::default() };
    let felt =
        MadeTexture { size: (1, 2), space: 1, stream: (4, 8, "archive:/CAB-1/CAB-1.resS"), ..Default::default() };
    let kinds: [(i32, u8); 12] = [
        (1, 0xf1),
        (4, 0xf4),
        (137, 137),
        (43, 43),
        (21, 21),
        (28, 28),
        (74, 74),
        (33, 33),
        (23, 23),
        (142, 142),
        (49, 49),
        (205, 205),
    ];
    let paths = [("assets/hats/hat.prefab", 0, 1), ("assets/hats/nod.anim", 0, 74), ("assets/hats/read:me.txt", 0, 49)];
    let objects: Vec<(i64, u32, Vec<u8>)> = vec![
        (1, 0, node("Hat", true, &[2, 3])),
        (2, 1, transform(1, [0.; 3], &[5, 7, 14], 0)),
        (3, 2, skinned_renderer(drawn, &[5], 5)),
        (4, 0, node("Brim", true, &[5])),
        (5, 1, transform(4, [1., 2., 3.], &[], 2)),
        (6, 0, node("Pin", true, &[7, 8, 9])),
        (7, 1, transform(6, [0., 0., 9.], &[], 2)),
        (8, 7, Out::default().to(6).to(44).0),
        (9, 8, mesh_renderer(6, 1)),
        // The game shows this one only at times.
        (13, 0, node("Rain", false, &[14, 15, 16])),
        (14, 1, transform(13, [0.; 3], &[], 2)),
        (15, 7, Out::default().to(13).to(44).0),
        (16, 8, mesh_renderer(13, 1)),
        (43, 3, shape.bytes()),
        (44, 3, mesh(false).bytes()),
        (21, 4, wool.bytes()),
        (28, 5, felt.bytes()),
        (74, 6, nod.bytes()),
        (49, 10, Out::default().text("read:me").text("Wear it well.").0),
        (142, 9, bundle(&paths)),
    ];
    Serialized {
        trees: false,
        kinds: kinds.map(|(class, hash)| Typed { class, hash: [hash; 16], nodes: Vec::new() }).into(),
        objects,
        ..Serialized::default()
    }
}

fn profile(test: &str, archive: &[u8]) -> Profile {
    let dir = folder(test);
    fs::create_dir_all(dir.join("Data/StreamingAssets")).unwrap();
    fs::write(dir.join("Data/StreamingAssets/hats.ab"), archive).unwrap();
    fs::write(dir.join("Data/StreamingAssets/settings.xml"), "<settings/>").unwrap();
    fs::write(dir.join("layouts.txt"), layouts()).unwrap();
    let mappings = text(dir.join("layouts.txt"));
    Profile { folders: vec![text(dir.join("Data"))], engine: "unity".into(), mappings, ..Profile::default() }
}

fn hats(test: &str) -> Viewer {
    opened(profile(test, &scene().bytes())).0
}

const HAT: &str = "assets/hats/Hat.GameObject";
const NOD: &str = "assets/hats/Nod.AnimationClip";
const FELT: &str = "StreamingAssets/hats.ab/Felt.Texture2D";

fn model(viewer: &Viewer, path: &str, archive: Option<usize>) -> Model {
    viewer.library.asset(&File { path: path.into(), archive }, |reader, path| reader.model(path)).unwrap()
}

fn every(viewer: &Viewer) -> Vec<String> {
    viewer.library.search(&Query::default(), 0, 80).unwrap().paths
}

#[test]
fn an_asset_lies_where_its_bundle_has_it_or_else_below_the_file_that_holds_it() {
    let (viewer, report) = opened(profile("unity-paths", &scene().bytes()));
    let wanted = [
        HAT,
        NOD,
        "assets/hats/read_me.TextAsset",
        FELT,
        "StreamingAssets/hats.ab/Hat #44.Mesh",
        "StreamingAssets/hats.ab/Hat.Mesh",
        "StreamingAssets/hats.ab/Wool.Material",
    ];
    assert_eq!(every(&viewer), wanted);
    assert_eq!((statuses(&report), report.files), (vec![("hats.ab", Status::Mounted)], 7));
    let kinds = viewer.library.kinds(&Query::default()).unwrap();
    let (one, two) = (|kind| (kind, 1), |kind| (kind, 3));
    assert_eq!(
        kinds,
        [two(Kind::Mesh), one(Kind::Animation), one(Kind::Text), one(Kind::Texture), one(Kind::Material)].into()
    );
    let about = viewer.about(&File::seen(HAT)).unwrap();
    assert_eq!((about.class.as_deref(), &about.views[..2]), (Some("GameObject"), &[View::Model, View::Properties][..]));
    let felt = File::seen(FELT);
    let parts = viewer.about(&felt).unwrap().parts;
    let whole = viewer.bytes(&felt, "", 0, 64).unwrap();
    assert_eq!((&*parts[0].name, viewer.bytes(&felt, &parts[0].name, 0, 64).unwrap()), (".Texture2D", whole));
    assert!(viewer.bytes(&felt, "D", 0, 64).is_err());
    let packet = viewer.text(&File::seen("assets/hats/read_me.TextAsset")).unwrap();
    assert_eq!(unpack(&packet).1, b"Wear it well.");
}

#[test]
fn a_prefab_is_a_model_of_all_that_it_shows_where_each_bone_puts_it() {
    let viewer = hats("unity-model");
    let model = model(&viewer, HAT, None);
    let names: Vec<_> = model.bones.iter().map(|bone| (&*bone.name, bone.parent)).collect();
    assert_eq!(names, [("Hat", None), ("Brim", Some(0)), ("Pin", Some(0)), ("Rain", Some(0))]);
    assert_eq!((model.positions[0], model.positions[4]), ([1., 2., 3.], [0., 1., 9.]));
    let nodes: Vec<_> = model.influences.iter().map(|held| held[0].0).collect();
    assert_eq!((nodes[0], nodes[4], model.positions.len()), (1, 2, 6));

    let packet = viewer.model(&File::seen(HAT)).unwrap();
    let header = unpack(&packet).0;
    assert_eq!((&header["triangles"], &header["bones"]), (&json!(2), &json!(4)));
    let part = header["parts"].as_array().unwrap().iter().find(|part| part["name"] == "Wool").unwrap();
    assert_eq!(part["texture"], FELT);
}

#[test]
fn a_mesh_by_itself_has_the_bones_and_the_materials_of_what_draws_it() {
    let viewer = hats("unity-mesh");
    let hat = model(&viewer, "StreamingAssets/hats.ab/Hat.Mesh", None);
    assert_eq!((hat.bones.len(), hat.positions[0]), (2, [1., 2., 3.]));
    // What shows a mesh that no bone moves is found by its name.
    let pin = model(&viewer, "StreamingAssets/hats.ab/Hat #44.Mesh", None);
    assert_eq!((pin.bones.len(), pin.positions[1], &*pin.slots[0].name), (0, [0., 1., 0.], "Wool"));
}

/// Returns how many parts the model of the hat has once `objects` are put in its file.
fn parts(test: &str, objects: Vec<(i64, u32, Vec<u8>)>) -> usize {
    let mut file = hat(43, mesh(true));
    put(&mut file, objects);
    model(&opened(profile(test, &packed("CAB-1", &file).bytes())).0, HAT, None).parts.len()
}

#[test]
fn what_a_renderer_has_for_shadows_or_without_a_material_is_not_shown() {
    let twice = MadeMesh { sections: vec![[0, 3, 0, 0, 0, 3]; 2], ..mesh(false) };
    let shadow = [Out::default().text("Wool_Shadow").0, MadeMaterial::default().bytes()[8..].to_vec()].concat();
    // The hat and its pin have a part each.
    assert_eq!(parts("unity-shown", Vec::new()), 2);
    assert_eq!(parts("unity-shown-sections", vec![(44, 3, twice.bytes())]), 2);
    assert_eq!(parts("unity-shown-caster", vec![(9, 8, mesh_renderer(6, 3))]), 1);
    assert_eq!(parts("unity-shown-shadow", vec![(21, 4, shadow)]), 1);
    // If nothing else is there, it is.
    let hat = (1, 0, node("Hat", true, &[2]));
    assert_eq!(parts("unity-shown-alone", vec![hat, (9, 8, mesh_renderer(6, 3))]), 1);
}

#[test]
fn the_names_of_its_objects_tell_the_levels_of_a_model_that_does_not_say_how_it_stores_them() {
    let levels = (12, 11, vec![0; 16]);
    let hat = (1, 0, node("Hat", true, &[2, 3, 12]));
    let pin = |name| (6, 0, node(name, true, &[7, 8, 9]));
    assert_eq!(parts("unity-levels-near", vec![levels.clone(), hat.clone(), pin("Pin_LOD0")]), 2);
    let far = pin("Hat_LOD2");
    let near = (4, 0, node("Hat_LOD1", true, &[5]));
    // The nearest that is there counts as near, whatever its number.
    assert_eq!(parts("unity-levels-lone", vec![levels.clone(), hat.clone(), pin("Pin_LOD1")]), 2);
    assert_eq!(parts("unity-levels-far", vec![levels, hat, near, far]), 1);
}

/// The hat with a renderer that refers to no mesh, beside a mesh of its name with the bone `bone`.
fn apart(bone: &str) -> Serialized {
    // The renderer has no material for the first section.
    let sections = vec![[0, 3, 0, 0, 0, 3]; 2];
    hat(0, MadeMesh { sections, bones: vec![crc32fast::hash(bone.as_bytes())], ..mesh(true) })
}

#[test]
fn a_renderer_without_a_mesh_draws_the_one_called_like_its_object_whose_bones_the_model_has() {
    let parts = |viewer: &Viewer, path: &str| {
        let model = model(viewer, path, None);
        (model.bones.len(), model.parts.len(), model.positions[0])
    };
    let open = |test, bone| opened(profile(test, &packed("CAB-1", &apart(bone)).bytes())).0;
    let viewer = open("unity-apart", "Brim");
    let mesh = "StreamingAssets/hats.ab/Hat.Mesh";
    assert_eq!(parts(&viewer, HAT), (4, 3, [1., 2., 3.]));
    assert_eq!(unpack(&viewer.buffers(&File::seen(HAT)).unwrap()).0["meshes"].as_array().unwrap().len(), 2);
    // By itself, the mesh has the bones and the materials of that model.
    assert_eq!(parts(&viewer, mesh), (4, 2, [1., 2., 3.]));
    let header = unpack(&viewer.model(&File::seen(mesh)).unwrap()).0;
    assert_eq!(header["parts"][1]["texture"], FELT);

    let viewer = open("unity-apart-other", "Heel");
    assert_eq!(parts(&viewer, HAT), (4, 1, [0., 0., 9.]));
    assert_eq!(parts(&viewer, mesh), (0, 2, [0., 0., 0.]));
}

#[test]
fn a_model_keeps_its_own_mesh_and_material_where_a_later_archive_has_others_of_their_paths() {
    let given = |cab, bone, textures| {
        let paths = [("hat.prefab", 0, 1), ("wool.mat", 0, 21), ("hat.mesh", 0, 43)];
        let paths = paths.map(|(name, preload, id)| (["assets/hats/", name].concat(), preload, id));
        let paths: Vec<_> = paths.iter().map(|(path, preload, id)| (&**path, *preload, *id)).collect();
        let wool = MadeMaterial { textures, ..Default::default() };
        let mut file = apart(bone);
        put(&mut file, vec![(21, 4, wool.bytes()), (142, 9, bundle(&paths))]);
        packed(cab, &file).bytes()
    };
    let profile = profile("unity-same", &given("CAB-1", "Brim", vec![("_MainTex", 28, [1., 1., 0., 0.])]));
    let later = Path::new(&profile.folders[0]).join("StreamingAssets/later.ab");
    fs::write(later, given("CAB-2", "Heel", Vec::new())).unwrap();
    let viewer = opened(profile).0;
    let shown = |archive| {
        let packet = viewer.model(&File { path: HAT.into(), archive }).unwrap();
        let parts = unpack(&packet).0["parts"].as_array().unwrap().clone();
        (parts.len(), parts.last().unwrap()["texture"].clone())
    };
    assert_eq!((shown(Some(0)), shown(None)), ((3, json!(FELT)), (1, Value::Null)));
}

#[test]
fn a_model_has_the_buffers_of_each_of_its_meshes() {
    let viewer = hats("unity-buffers");
    let packet = viewer.buffers(&File::seen(HAT)).unwrap();
    let (header, body) = unpack(&packet);
    let sizes = |sizes: &[(&str, usize)]| -> Vec<_> {
        sizes.iter().map(|(holds, size)| json!({ "holds": holds, "size": size })).collect()
    };
    let still = [("index", 6), ("position", 72), ("texcoord", 24)];
    let skinned = [&still[..], &[("blend", 24)]].concat();
    let meshes = header["meshes"].as_array().unwrap();
    let held = |at: usize| (&meshes[at]["moved"], &meshes[at]["buffers"]);
    assert_eq!(held(0), (&json!(true), &json!(sizes(&skinned))));
    assert_eq!(held(1), (&json!(false), &json!(sizes(&still))));
    assert_eq!((meshes.len(), body.len()), (2, 126 + 102));
    assert_eq!(body[102..110], [1f32.to_le_bytes(), [0; 4]].concat());
}

#[test]
fn a_clip_moves_the_model_whose_bones_it_names() {
    let viewer = hats("unity-clip");
    assert_eq!(viewer.library.partners(&File::seen(HAT)).unwrap().paths, [NOD]);
    assert_eq!(viewer.library.partners(&File::seen(NOD)).unwrap().paths[0], HAT);
    let packet = viewer.motion(&File::seen(HAT), &File::seen(NOD), 8, 9).unwrap();
    let (header, body) = unpack(&packet);
    assert_eq!((&header["samples"], &header["rate"], body.len()), (&json!(9), &json!(8.), 4 * 12 * 4));
    let numbers: Vec<_> = body.as_chunks().0.iter().map(|&four| f32::from_le_bytes(four)).collect();
    // At its end, only the brim has moved: 2 metres along X.
    assert_eq!(numbers[..12], [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.]);
    assert_eq!(numbers[12..24], [1., 0., 0., 2., 0., 1., 0., 0., 0., 0., 1., 0.]);
}

#[test]
fn a_picture_stands_upright_and_a_dds_file_keeps_its_rows() {
    let viewer = hats("unity-picture");
    let packet = viewer.picture(&File::seen(FELT), None).unwrap();
    let blue_first = [&PIXELS[4..], &PIXELS[..4]].concat();
    assert_eq!(unpack(&packet).1, blue_first);
    let to = folder("unity-picture-to");
    run(&viewer.library, &[Pick::File(File::seen(FELT))], &to, DDS);
    assert!(fs::read(to.join("StreamingAssets/hats.ab/Felt.dds")).unwrap().ends_with(&PIXELS));
    let bytes = viewer.bytes(&File::seen(FELT), ".resS", 0, 99).unwrap();
    assert_eq!(bytes, PIXELS);
    // What is kept apart counts as well.
    let own = viewer.bytes(&File::seen(FELT), "", 0, 9_999).unwrap();
    let measured = measure(&viewer.library, &[Pick::File(File::seen(FELT))]).unwrap();
    assert_eq!(measured.total.bytes, (own.len() + PIXELS.len()) as u64);
}

#[test]
fn properties_and_uses_lead_to_other_assets() {
    let viewer = hats("unity-properties");
    let wool = File::seen("StreamingAssets/hats.ab/Wool.Material");
    let found = viewer.nodes(&wool, None, "_MainTex", 0, 80).unwrap();
    assert_eq!(found.nodes[0].name, "_MainTex");
    let link = viewer.nodes(&wool, None, "Felt", 0, 80).unwrap();
    assert_eq!(link.nodes[0].path.as_deref(), Some(FELT));
    let uses = |path: &str| -> Vec<_> {
        viewer.uses(&File::seen(path)).unwrap().into_iter().map(|held| held.link.name).collect()
    };
    assert_eq!(uses("StreamingAssets/hats.ab/Wool.Material"), [FELT]);
    let hat = ["StreamingAssets/hats.ab/Hat #44.Mesh", "StreamingAssets/hats.ab/Hat.Mesh"];
    assert_eq!(uses(HAT)[..2], hat);
    let read = viewer.material(&wool).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap()["textures"][0]["texture"]["path"], FELT);
}

#[test]
fn assets_become_pictures_models_and_json() {
    let viewer = hats("unity-extract");
    let to = folder("unity-extract-to");
    let made = run(&viewer.library, &[below("", None)], &to, PNG);
    assert_eq!(made.progress.problems, 0, "{:?}", made.listed);
    let wanted = [
        "StreamingAssets/hats.ab/Felt.png",
        "StreamingAssets/hats.ab/Hat #44.Mesh.glb",
        "StreamingAssets/hats.ab/Hat.Mesh.glb",
        "StreamingAssets/hats.ab/Wool.Material.json",
        "assets/hats/Hat.glb",
        "assets/hats/Nod.AnimationClip.json",
        "assets/hats/read_me.TextAsset",
    ];
    assert_eq!(held(&to), wanted);
    let glb = fs::read(to.join("assets/hats/Hat.glb")).unwrap();
    let file = Parsed::validated(&glb).unwrap();
    file.validate_references().unwrap();
    assert_eq!((front(&file), file.positions(0).unwrap()[0]), (1., [-1., 2., 3.]));
    let json: Value = serde_json::from_slice(&fs::read(to.join(wanted[3])).unwrap()).unwrap();
    let texture = &json[0]["properties"]["m_SavedProperties"]["m_TexEnvs"]["_MainTex"]["m_Texture"];
    assert_eq!((&json[0]["class"], texture), (&json!("Material"), &json!(FELT)));
}

#[test]
fn a_scrambled_archive_is_locked_until_the_tables_are_chosen() {
    let mut profile = profile("unity-scrambled", &scrambled(&scene()));
    assert_eq!(statuses(&opened(profile.clone()).1), [("hats.ab", Status::Locked)]);
    let hex: String = tables().iter().map(|byte| format!("{byte:02x}")).collect();
    let keyfile = Path::new(&profile.mappings).with_file_name("tables.txt");
    fs::write(&keyfile, hex).unwrap();
    profile.keyfile = text(keyfile.clone());
    assert_eq!(every(&opened(profile.clone()).0).len(), 7);
    fs::write(keyfile, "secret").unwrap();
    let error = library::open(profile, None).err().unwrap();
    assert_eq!(format!("{error:#}"), "keys-tables");
}

#[test]
fn a_game_without_layouts_says_what_to_choose() {
    let mut profile = profile("unity-layouts", &scene().bytes());
    profile.mappings.clear();
    let (viewer, _) = opened(profile);
    let texture = every(&viewer).into_iter().find(|path| path.ends_with(".Texture2D")).unwrap();
    let error = viewer.picture(&File::seen(&texture), None).unwrap_err();
    assert_eq!(error.to_string(), "needs-layouts");
}

#[test]
fn what_was_found_out_about_a_game_is_kept_until_its_files_change() {
    let profile = profile("unity-kept", &scene().bytes());
    let kept = folder("unity-kept-in");
    let open = || {
        let (library, _) = library::open(profile.clone(), Some(&kept)).unwrap();
        every(&Viewer::new(library))
    };
    let first = open();
    let file = kept.join("unity").read_dir().unwrap().next().unwrap().unwrap().path();
    assert_eq!((first.len(), open()), (7, first.clone()));
    // One that is damaged is as if there were none.
    fs::write(&file, b"FolioUn1damaged").unwrap();
    assert_eq!(open(), first);
    let archive = Path::new(&profile.folders[0]).join("StreamingAssets/hats.ab");
    fs::write(archive, Archive::of(vec![("CAB-1", Serialized::hats(21).bytes())]).bytes()).unwrap();
    assert_eq!(open(), ["StreamingAssets/hats.ab/Cap.Texture2D"]);
}
