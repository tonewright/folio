// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a material looks like on a model: its colour texture, and how that covers the model.

use crate::library::Library;
use anyhow::{Context, Result};
use scena_wire::Format;
use serde::Serialize;
use urtext_unreal::{find_value, Material, Object, Texture, Value, Worker};

/// The longest side of a model's texture, in pixels.
const SIDE: u32 = 2048;
/// The most materials that are followed from an instance to its parents.
const PARENTS: usize = 16;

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

/// A texture that a material or one of its parents binds.
struct Held {
    name: String,
    path: Option<String>,
    master: bool,
}

/// The levels of a texture in one piece, for a [`scena_wire::Texture`].
pub struct Pixels {
    pub format: Format,
    pub width: u32,
    pub height: u32,
    pub levels: u32,
    pub srgb: bool,
    pub bytes: Vec<u8>,
}

impl Library {
    /// Returns the look of the material that the engine calls `name`. What an instance leaves out is its parent's.
    pub fn look(&self, name: &str) -> Look {
        let (mut textures, mut coverage) = (Vec::<Held>::new(), None);
        let mut next = self.link(name).path;
        for _ in 0..PARENTS {
            let Some((material, stated)) = next.and_then(|path| self.stated(&path).ok()) else { break };
            coverage = coverage.or(stated);
            for held in material.textures {
                if !textures.iter().any(|other| other.name == held.name) {
                    let path = held.texture.and_then(|texture| self.linked(&texture)?.path);
                    textures.push(Held { name: held.name, path, master: material.master });
                }
            }
            next = material.parent.and_then(|parent| self.linked(&parent)?.path);
        }
        // A master material binds stand-ins to every parameter, so what an instance binds goes before them.
        let known = textures.into_iter().filter_map(|held| Some(((held.master, rank(&held.name)?), held.path?)));
        let texture = known.min_by_key(|(order, _)| *order).map(|(_, path)| path);
        Look { texture, coverage: coverage.unwrap_or_default() }
    }

    /// Reads a material, and how it covers if it states that itself.
    fn stated(&self, path: &str) -> Result<(Material, Option<Coverage>)> {
        let mut worker = Worker::default();
        let loaded = self.game().package(path, &mut worker)?.context("This file is not mounted.")?.load()?;
        let read = |object| Ok(Material::read(object)?.map(|material| (material, coverage(object))));
        loaded.package.find(read)?.context("This file is not a material.")
    }

    /// Reads a texture as the GPU keeps it where a browser can do so too, and as RGBA otherwise.
    pub fn pixels(&self, path: &str) -> Result<Pixels> {
        let mut worker = Worker::default();
        let mut loaded = self.game().package(path, &mut worker)?.context("This file is not mounted.")?.load()?;
        let texture = loaded.package.find(Texture::read)?.context("No texture levels")?;
        let format = match texture.dxgi() {
            Some(71 | 72) => Some(Format::Bc1),
            Some(74 | 75) => Some(Format::Bc2),
            Some(77 | 78) => Some(Format::Bc3),
            Some(98 | 99) => Some(Format::Bc7),
            _ => None,
        };
        let srgb = texture.srgb;
        if let Some(format) = format {
            let mut held: Option<Pixels> = None;
            for level in texture.levels.iter().filter(|level| level.width.max(level.height) <= SIDE) {
                match (loaded.streams.pixels(level)?, &mut held) {
                    (Some(bytes), Some(held)) => {
                        held.levels += 1;
                        held.bytes.extend_from_slice(bytes);
                    }
                    (Some(bytes), None) => {
                        let (width, height, bytes) = (level.width, level.height, bytes.to_vec());
                        held = Some(Pixels { format, width, height, levels: 1, srgb, bytes });
                    }
                    (None, Some(_)) => break,
                    (None, None) => {}
                }
            }
            return held.context("No texture levels");
        }
        let image = super::texture::decode(&texture, &mut loaded.streams, SIDE)?.context("No texture levels")?;
        Ok(Pixels {
            format: Format::Rgba8,
            width: image.width,
            height: image.height,
            levels: 1,
            srgb,
            bytes: image.rgba,
        })
    }
}

/// How likely a parameter of this name is the colour texture, 0 being best, or `None` if it is another texture.
fn rank(name: &str) -> Option<usize> {
    let name: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    COLOUR
        .iter()
        .position(|known| *known == name)
        .or_else(|| COLOURED.iter().position(|part| name.contains(part)).map(|at| COLOUR.len() + at))
}

fn coverage(object: Object) -> Option<Coverage> {
    let held = object.properties().ok()?;
    let mode = match find_value(&held, &["BasePropertyOverrides", "bOverride_BlendMode"]) {
        Some(Value::Bool(true)) => find_value(&held, &["BasePropertyOverrides", "BlendMode"]),
        _ => find_value(&held, &["BlendMode"]),
    };
    let Value::Name(mode) = mode? else { return None };
    Some(match mode.rsplit("::").next().unwrap_or_default() {
        "BLEND_Opaque" => Coverage::Solid,
        "BLEND_Masked" => Coverage::Cutout,
        _ => Coverage::Blend,
    })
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
