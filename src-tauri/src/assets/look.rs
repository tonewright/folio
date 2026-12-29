// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a material looks like on a model: its colour texture, and how that covers the model.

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

/// Unity's newer name for it, which in other games can be a mask. So it comes last.
const UNLIKELY: &str = "basemap";

/// How a texture's alpha is used, in Scena's words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Coverage {
    #[default]
    Solid,
    Cutout,
    Blend,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// The path of the colour texture, if one is known by its name and the game has it.
    pub texture: Option<String>,
    pub coverage: Coverage,
}

/// How likely a parameter of this name is the colour texture, 0 being best, or `None` if it is another texture.
pub fn rank(name: &str) -> Option<usize> {
    let name: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    COLOUR
        .iter()
        .position(|known| *known == name)
        .or_else(|| COLOURED.iter().position(|part| name.contains(part)).map(|at| COLOUR.len() + at))
        .or_else(|| (name == UNLIKELY).then_some(COLOUR.len() + COLOURED.len()))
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
            (&["BaseMap", "Rock_Diff"], Some("Rock_Diff")),
            (&["_BumpMap", "_BaseMap"], Some("_BaseMap")),
            (&["Normal", "PBRCubeMap"], None),
        ] {
            assert_eq!(best(names).map(|(_, name)| name), wanted);
        }
    }
}
