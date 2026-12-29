// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The classes of Unity's objects, by the number that the engine gives each.

use crate::catalogue::Naming;
use crate::kind::Kind;
use crate::names::extension;
use std::borrow::Cow;
use urtext_unity::Wanted;

pub const GAME_OBJECT: i32 = 1;
pub const TRANSFORMS: [i32; 2] = [4, 224];
pub const MESH_RENDERER: i32 = 23;
pub const TEXTURE: i32 = 28;
pub const MESH_FILTER: i32 = 33;
pub const MESH: i32 = 43;
pub const TEXT: i32 = 49;
pub const CLIP: i32 = 74;
pub const SKINNED_RENDERER: i32 = 137;
pub const LEVELS: i32 = 205;
const MATERIAL: i32 = 21;

/// The class, its name and its kind.
type Class = (i32, &'static str, Kind);

/// The classes that Folio lists wherever they lie.
const LISTED: [Class; 11] = [
    (MATERIAL, "Material", Kind::Material),
    (TEXTURE, "Texture2D", Kind::Texture),
    (MESH, "Mesh", Kind::Mesh),
    (48, "Shader", Kind::Package),
    (TEXT, "TextAsset", Kind::Text),
    (CLIP, "AnimationClip", Kind::Animation),
    (83, "AudioClip", Kind::Package),
    (89, "Cubemap", Kind::Package),
    (90, "Avatar", Kind::Package),
    (91, "AnimatorController", Kind::Package),
    (213, "Sprite", Kind::Package),
];
/// Others that an asset bundle often has by path.
const OTHERS: [(i32, &str); 13] = [
    (GAME_OBJECT, "GameObject"),
    (84, "RenderTexture"),
    (114, "MonoBehaviour"),
    (115, "MonoScript"),
    (117, "Texture3D"),
    (128, "Font"),
    (142, "AssetBundle"),
    (187, "Texture2DArray"),
    (221, "AnimatorOverrideController"),
    (240, "AudioMixerController"),
    (290, "AssetBundleManifest"),
    (329, "VideoClip"),
    (687_078_895, "SpriteAtlas"),
];

/// What the index lists: the classes above, everything that an asset bundle has by path, and what draws the meshes.
pub fn wanted() -> Wanted {
    Wanted::new(LISTED.iter().map(|(class, ..)| *class).chain([SKINNED_RENDERER])).with_paths()
}

/// Whether a person sees the objects of a class. A renderer only tells how a mesh is drawn.
pub fn is_shown(class: i32) -> bool {
    class != SKINNED_RENDERER
}

pub fn name(class: i32) -> Cow<'static, str> {
    let named = LISTED.iter().map(|&(held, name, _)| (held, name)).chain(OTHERS).find(|(held, _)| *held == class);
    named.map_or_else(|| Cow::Owned(format!("Class{class}")), |(_, name)| Cow::Borrowed(name))
}

/// The end of the name of what an asset keeps apart from its object, such as the pixels of a texture.
pub const APART: &str = ".resS";

pub struct Assets;

fn has_extension(path: &str, name: &str) -> bool {
    extension(path).eq_ignore_ascii_case(name)
}

impl Naming for Assets {
    fn is_asset(&self, path: &str) -> bool {
        !path.ends_with(APART)
    }

    /// An object of a scene has to be opened to tell whether it is a model.
    fn kind(&self, path: &str) -> Option<Kind> {
        if has_extension(path, "GameObject") {
            return None;
        }
        Some(LISTED.iter().find(|(_, name, _)| has_extension(path, name)).map_or(Kind::Package, |&(.., kind)| kind))
    }

    fn stored(&self, path: &str) -> Vec<(&'static str, String)> {
        let apart = ["Texture2D", "Mesh", "AnimationClip"].iter().any(|name| has_extension(path, name));
        let apart = apart.then(|| (APART, format!("{path}{APART}")));
        std::iter::once(("", path.to_owned())).chain(apart).collect()
    }

    fn wholes(&self, _: &str) -> Vec<String> {
        Vec::new()
    }

    /// Pictures and whole models take the short name. A mesh or a material often has the name of either.
    fn converted(&self, path: &str, extension: &str) -> Option<String> {
        let short = ["Texture2D", "GameObject"].iter().any(|name| has_extension(path, name));
        path.rsplit_once('.').filter(|_| short).map(|(stem, _)| format!("{stem}.{extension}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_class_at_the_end_of_a_path_tells_the_kind_and_the_name_of_the_converted_file() {
        for (path, kind, wanted) in [
            ("a/Hat.Texture2D", Some(Kind::Texture), Some("a/Hat.png")),
            ("a/Hat.v2.gameobject", None, Some("a/Hat.v2.png")),
            ("a/Hat.Mesh", Some(Kind::Mesh), None),
            ("a/Hat.Class77", Some(Kind::Package), None),
        ] {
            assert_eq!((Assets.kind(path), Assets.converted(path, "png").as_deref()), (kind, wanted), "{path}");
        }
        assert_eq!((name(28), name(77)), ("Texture2D".into(), "Class77".into()));
    }
}
