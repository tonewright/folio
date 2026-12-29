// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The material of a package.

use super::document::{channels, colour};
use super::hand::Hand;
use crate::assets::look::{rank, Coverage, Look};
use crate::assets::material::{Amount, Bound, Choice, Parameters, Tint};
use crate::assets::Link;
use crate::fault::Fault;
use anyhow::{Context, Result};
use urtext_unreal::{find_value, Material, Object, Package, Property, Reference, Value};

/// Returns the material of a package with the object that states it.
fn read<'p>(package: &'p Package<'p>) -> Result<(Object<'p>, Material)> {
    let read = |object| Ok(Material::read(object)?.map(|material| (object, material)));
    package.find(read)?.context(Fault::NotAMaterial)
}

impl Hand<'_> {
    pub fn parameters(&mut self, path: &str) -> Result<Parameters> {
        let names = self.names();
        let linked = |reference: &Option<Reference>| -> Option<Link> { names.linked(reference.as_ref()?) };
        self.loaded(path, |loaded| {
            let (object, material) = read(&loaded.package)?;
            // Its textures are read apart from its properties, so they show even if those cannot be read.
            let (colours, numbers) = stated(object);
            let bound = |held: urtext_unreal::assets::TextureParameter| Bound {
                texture: linked(&held.texture),
                name: held.name,
            };
            Ok(Parameters {
                parent: linked(&material.parent),
                textures: material.textures.into_iter().map(bound).collect(),
                colours,
                numbers,
                switches: material.switches.into_iter().map(|held| Choice { name: held.name, on: held.on }).collect(),
            })
        })
    }

    /// Returns the look of the material that the engine calls `name`. What an instance leaves out is its parent's.
    pub fn look_of(&mut self, name: &str) -> Look {
        let names = self.names();
        let mut read = |path: Option<String>| self.of_game(&path?, |loaded| Ok(read(&loaded.package)?.1)).ok();
        let Some(mut material) = read(names.link(name).path) else { return Look::default() };
        material.inherit(|parent| read(names.linked(parent)?.path));
        let coverage = match material.blend.as_deref() {
            None | Some("BLEND_Opaque") => Coverage::Solid,
            Some("BLEND_Masked") => Coverage::Cutout,
            Some(_) => Coverage::Blend,
        };
        // A material binds stand-ins to every parameter, so what an instance sets goes before them. Another texture does
        // not stand in for one that the open archives lack.
        let known = material.textures.iter().filter_map(|held| {
            let texture = names.linked(held.texture.as_ref()?)?;
            Some(((held.default, rank(&held.name)?), texture.path))
        });
        let texture = known.min_by_key(|(order, _)| *order).and_then(|(_, path)| path);
        Look { texture, coverage }
    }
}

/// Returns the colours and the numbers that a material instance states.
fn stated(object: Object) -> (Vec<Tint>, Vec<Amount>) {
    let held = object.properties().unwrap_or_default();
    let colours = parameters(&held, "VectorParameterValues").filter_map(|(name, value)| match value {
        Value::Numbers(held) => Some(Tint { name, colour: colour(held)?, stated: channels(held) }),
        _ => None,
    });
    let numbers = parameters(&held, "ScalarParameterValues").filter_map(|(name, value)| match value {
        Value::Float(value) => Some(Amount { name, value: value.to_string() }),
        Value::Double(value) => Some(Amount { name, value: value.to_string() }),
        _ => None,
    });
    (colours.collect(), numbers.collect())
}

/// Returns the name and the value of each parameter in the list `list`.
fn parameters<'a, 'p>(held: &'a [Property<'p>], list: &str) -> impl Iterator<Item = (String, &'a Value<'p>)> {
    let elements = match find_value(held, &[list]) {
        Some(Value::Array(elements)) => elements.as_slice(),
        _ => &[],
    };
    elements.iter().filter_map(|element| {
        let Value::Struct(held) = element else { return None };
        // Before Unreal Engine 4.19 a parameter had a name alone.
        let name = find_value(held, &["ParameterInfo", "Name"]).or_else(|| find_value(held, &["ParameterName"]))?;
        let Value::Name(name) = name else { return None };
        Some((name.to_string(), find_value(held, &["ParameterValue"])?))
    })
}
