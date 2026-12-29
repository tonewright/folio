// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The material of an asset.

use super::document::shown;
use super::hand::Hand;
use crate::assets::look::{rank, Coverage, Look};
use crate::assets::material::{Amount, Bound, Choice, Parameters, Tint};
use crate::fault::Fault;
use anyhow::{Context, Result};
use urtext_unity::{Material, Opened, Reference};

/// The first place in the queue of materials that cover what is behind them only where their texture does.
const CUT: u32 = 2450;
/// The first of those that can be seen through.
const SEEN_THROUGH: u32 = 3000;

impl Hand<'_> {
    pub fn parameters(&mut self, path: &str) -> Result<Parameters> {
        let object = self.object(path)?;
        let fields = object.loaded.fields()?;
        let material = Material::read(&fields)?.context(Fault::NotAMaterial)?;
        let tint = |&(name, colour): &(&str, [f32; 4])| Tint {
            name: name.into(),
            colour: shown(colour),
            stated: colour.map(|n| n.to_string()).to_vec(),
        };
        let whole = material.integers.iter().map(|(name, n)| (*name, n.to_string()));
        let numbers = material.floats.iter().map(|(name, n)| (*name, n.to_string())).chain(whole);
        let mut textures = Vec::with_capacity(material.textures.len());
        for held in &material.textures {
            let texture = held.texture.and_then(|to| self.link(&object.file, to));
            textures.push(Bound { name: held.name.into(), texture });
        }
        Ok(Parameters {
            parent: None,
            textures,
            colours: material.colours.iter().map(tint).collect(),
            numbers: numbers.map(|(name, value)| Amount { name: name.into(), value }).collect(),
            switches: material.keywords.iter().map(|&name| Choice { name: name.into(), on: true }).collect(),
        })
    }

    /// Whether the material that a reference in `from` leads to is there for a shadow alone: its name says so, and it has no
    /// texture at all. Shapes with one lie on what throws the shadow.
    pub fn is_shadow(&mut self, from: &Opened, to: Reference) -> bool {
        let Some(at) = self.leads(from, to) else { return false };
        let named = self.game.held.asset(at).is_some_and(|asset| asset.name.to_ascii_lowercase().contains("shadow"));
        let Some(object) = named.then(|| self.at(at).ok()).flatten() else { return false };
        let bare = object.loaded.fields().ok().and_then(|fields| {
            let material = Material::read(&fields).ok()??;
            Some(material.textures.iter().all(|held| held.texture.is_none()))
        });
        bare.unwrap_or(false)
    }

    /// Returns the look of the material at `path`.
    pub fn look_of(&mut self, path: &str) -> Result<Look> {
        let object = self.object(path)?;
        let fields = object.loaded.fields()?;
        let material = Material::read(&fields)?.context(Fault::NotAMaterial)?;
        let set = |keyword: &str| material.keywords.contains(&keyword);
        let coverage = match material.queue {
            Some(SEEN_THROUGH..) => Coverage::Blend,
            Some(CUT..) => Coverage::Cutout,
            _ if set("_ALPHABLEND_ON") || set("_SURFACE_TYPE_TRANSPARENT") => Coverage::Blend,
            _ if set("_ALPHATEST_ON") => Coverage::Cutout,
            _ => Coverage::Solid,
        };
        let known = material.textures.iter().filter_map(|held| Some((rank(held.name)?, held.texture?)));
        let texture = known.min_by_key(|(order, _)| *order).and_then(|(_, to)| self.path(&object.file, to));
        let texture = texture.filter(|path| path.ends_with(".Texture2D"));
        Ok(Look { texture, coverage })
    }
}
