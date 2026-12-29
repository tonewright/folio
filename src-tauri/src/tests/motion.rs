// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Animations of an Unreal Engine game.

use super::*;
use serde_json::json;
use urtext_unreal_fixtures::{
    clip, package_of, skeletal_mesh, skeleton_alone, FixtureLod, FixtureSection, Import, Played, IMPORTS, NAMES,
};

/// A game with a model of three bones, its skeleton, an animation of the skeleton and one of another.
fn hats(test: &str, additive: Option<&'static str>) -> Viewer {
    let section = FixtureSection { slot: 0, first: 0, triangles: 2, base_vertex: 0, vertices: 4, bones: vec![2, 0] };
    let data = skeletal_mesh(&[FixtureLod { sections: vec![section], inline: true }], false, 6, 4);
    let names = [&NAMES[..], &["/Game/Hat/Hat_Skeleton", "Hat_Skeleton", "Skeleton"]].concat();
    let skeleton = [
        Import { class: "None", outer: 0, name: "/Game/Hat/Hat_Skeleton" },
        Import { class: "Skeleton", outer: -(IMPORTS.len() as i32) - 1, name: "Hat_Skeleton" },
    ];
    let imports: Vec<_> = IMPORTS.into_iter().chain(skeleton).collect();
    let model = Export { class: -3, outer: 0, name: "SkeletalMesh", flags: 0, data };
    let files = [
        (["Client/Content/Hat/SK_Hat.uasset", "Client/Content/Hat/SK_Hat.uexp"], {
            package_of(&names, &imports, &[model], 1, 522, None)
        }),
        (["Client/Content/Hat/Hat_Skeleton.uasset", "Client/Content/Hat/Hat_Skeleton.uexp"], skeleton_alone()),
        (["Client/Content/Hat/Moves/Nod.uasset", "Client/Content/Hat/Moves/Nod.uexp"], {
            Played { additive, ..Played::of("one segment") }.package()
        }),
        (["Client/Content/Hat/Moves/Wave.uasset", "Client/Content/Hat/Moves/Wave.uexp"], {
            let (uasset, uexp) = Played::of("one segment").package();
            (uasset, [uexp, vec![0; 99]].concat())
        }),
    ];
    let files = files.into_iter().flat_map(|([head, body], (uasset, uexp))| [(head, uasset), (body, uexp)]).collect();
    open_files(test, "kuro", files)
}

const MODEL: &str = "Client/Content/Hat/SK_Hat.uasset";
const NOD: &str = "Client/Content/Hat/Moves/Nod.uasset";
const WAVE: &str = "Client/Content/Hat/Moves/Wave.uasset";

#[test]
fn an_animation_and_a_model_of_one_skeleton_find_each_other() {
    let viewer = hats("partners", None);
    let about = viewer.about(&File::seen(NOD)).unwrap();
    assert_eq!((about.kind, about.views[0]), (Kind::Animation, View::Animation));
    let found = viewer.library.partners(&File::seen(MODEL)).unwrap();
    // The largest shows first.
    assert_eq!((found.paths, found.first), (vec![NOD.to_owned(), WAVE.to_owned()], 1));
    assert_eq!(viewer.library.partners(&File::seen(NOD)).unwrap().paths, [MODEL]);
    assert_eq!(viewer.library.partners(&File::seen("Client/Content/Hat/Hat_Skeleton.uasset")).unwrap().paths, [""; 0]);
}

#[test]
fn an_animation_poses_the_bones_that_it_moves_as_its_codec_says() {
    let viewer = hats("poses", None);
    let bones = viewer.library.asset(&File::seen(MODEL), |reader, path| reader.bones(path)).unwrap();
    let motion = viewer.library.asset(&File::seen(NOD), |reader, path| reader.motion(path, &bones, 0..1)).unwrap();
    // The first track moves the second bone. No track moves the first.
    let wanted = &clip("one segment").1[0];
    let (root, head) = (motion.poses[0][0], motion.poses[0][1]);
    assert_eq!((root.rotation, root.translation), (bones[0].pose.rotation, bones[0].pose.translation));
    assert_eq!([&head.rotation[..], &head.translation, &head.scale].concat(), wanted[1..11]);
}

#[test]
fn the_samples_of_an_animation_are_given_a_part_at_a_time_up_to_its_end() {
    let viewer = hats("samples", None);
    let of = |first, count| {
        let packet = viewer.motion(&File::seen(MODEL), &File::seen(NOD), first, count).unwrap();
        let (header, body) = unpack(&packet);
        (header["samples"].as_u64().unwrap() as usize, header["rate"].clone(), body.len() / (3 * 12 * 4))
    };
    let (samples, rate, held) = of(0, 2);
    assert!(samples > 2 && rate.as_f64().unwrap() > 0., "{samples} {rate}");
    assert_eq!((held, of(samples - 1, 9).2, of(samples, 9).2), (2, 1, 0));
    assert_eq!(json!(of(0, usize::MAX).0), json!(samples));
}

#[test]
fn an_animation_that_adds_to_another_moves_the_model_from_where_it_rests() {
    let viewer = hats("adds", Some("AAT_LocalSpaceBase"));
    let bones = viewer.library.asset(&File::seen(MODEL), |reader, path| reader.bones(path)).unwrap();
    let motion = viewer.library.asset(&File::seen(NOD), |reader, path| reader.motion(path, &bones, 0..1)).unwrap();
    let (rest, now, added) = (bones[1].pose, motion.poses[0][1], &clip("one segment").1[0][5..8]);
    for ((now, rest), added) in now.translation.iter().zip(rest.translation).zip(added) {
        assert!((now - rest - added).abs() < 1e-4);
    }
}
