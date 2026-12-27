// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a material looks like on a model: its colour texture, and how that covers the model.

use super::material;
use crate::library::{File, Library};
use serde::Serialize;

/// The names that materials have for their colour texture, in lower case without spaces and marks, best first.
const COLOUR: [&str; 15] = [
    "basecolor",
    "basecolour",
    "basecolortexture",
    "basecoltex",
    "basecolormap",
    "maintex",
    "maintexture",
    "albedo",
    "diffuse",
    "basedifftexture",
    "basedifftex",
    "basetex",
    "basetexture",
    "base",
    "d",
];
/// What the name of another colour texture has in it.
const COLOURED: [&str; 4] = ["basecol", "albedo", "diffuse", "diff"];

/// How a texture's alpha is used, in Scena's words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Coverage {
    #[default]
    Solid,
    Cutout,
    Blend,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// The path of the colour texture, if one is known by its name and is mounted.
    pub texture: Option<String>,
    pub coverage: Coverage,
}

/// Returns the look of the material that the engine calls `name`. What an instance leaves out is its parent's.
pub fn look(library: &Library, name: &str) -> Look {
    let read = |path: Option<String>| {
        let material = library.package(&File::seen(&path?), |loaded| Ok(material::read(&loaded.package)?.1));
        material.ok()
    };
    let Some(mut material) = read(library.link(name).path) else { return Look::default() };
    material.inherit(|parent| read(library.linked(parent)?.path));
    let coverage = match material.blend.as_deref() {
        None | Some("BLEND_Opaque") => Coverage::Solid,
        Some("BLEND_Masked") => Coverage::Cutout,
        Some(_) => Coverage::Blend,
    };
    // A material binds stand-ins to every parameter, so what an instance sets goes before them.
    let known = material.textures.iter().filter_map(|held| {
        let path = library.linked(held.texture.as_ref()?)?.path?;
        Some(((held.default, rank(&held.name)?), path))
    });
    let texture = known.min_by_key(|(order, _)| *order).map(|(_, path)| path);
    Look { texture, coverage }
}

/// How likely a parameter of this name is the colour texture, 0 being best, or `None` if it is another texture.
fn rank(name: &str) -> Option<usize> {
    let name: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    COLOUR
        .iter()
        .position(|known| *known == name)
        .or_else(|| COLOURED.iter().position(|part| name.contains(part)).map(|at| COLOUR.len() + at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colour_texture_is_told_by_the_name_of_its_parameter() {
        let best = |names: &[&'static str]| names.iter().copied().filter_map(|name| Some((rank(name)?, name))).min();
        for (names, wanted) in [
            (&["Ramp", "MatCapTex", "MainTex", "TypeMask"][..], Some("MainTex")),
            (&["Second_BaseColor", "Base Color"], Some("Base Color")),
            (&["BaseNormalTexture", "BaseDiffTexture"], Some("BaseDiffTexture")),
            (&["Rock_Normal", "Rock_Diff"], Some("Rock_Diff")),
            (&["Normal", "PBRCubeMap"], None),
        ] {
            assert_eq!(best(names).map(|(_, name)| name), wanted);
        }
    }
}
