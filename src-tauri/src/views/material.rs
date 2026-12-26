// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A material as its parameters.

use super::Link;
use crate::document::{channels, colour};
use crate::library::{File, Library};
use anyhow::{Context, Result};
use serde::Serialize;
use urtext_unreal::{find_value, Material, Object, Property, Value, Worker};

/// What a material sets. A material instance states only what differs from its parent.
#[derive(Debug, Serialize)]
pub struct Parameters {
    pub parent: Option<Link>,
    pub textures: Vec<Bound>,
    pub colours: Vec<Tint>,
    pub numbers: Vec<Amount>,
    pub switches: Vec<Choice>,
}

#[derive(Debug, Serialize)]
pub struct Bound {
    pub name: String,
    pub texture: Option<Link>,
}

#[derive(Debug, Serialize)]
pub struct Tint {
    pub name: String,
    /// In sRGB.
    pub colour: [u8; 4],
    /// Red, green, blue and alpha as the file states them: linear, and often above 1.
    pub stated: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Amount {
    pub name: String,
    /// As text, as JSON has no way to write every number.
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct Choice {
    pub name: String,
    pub on: bool,
}

impl Library {
    pub fn material(&self, file: &File) -> Result<Parameters> {
        let source = self.source(file)?;
        let mut worker = Worker::default();
        let loaded = source.package(&file.path, &mut worker)?.context("This file is not mounted.")?.load()?;
        let read = |object| Ok(Material::read(object)?.map(|material| (object, material)));
        let (object, material) = loaded.package.find(read)?.context("This file is not a material.")?;
        // Its textures are read apart from its properties, so they show even if those cannot be read.
        let (colours, numbers) = stated(object);
        Ok(Parameters {
            parent: material.parent.as_ref().and_then(|parent| self.linked(parent)),
            textures: material
                .textures
                .into_iter()
                .map(|held| Bound { texture: held.texture.as_ref().and_then(|t| self.linked(t)), name: held.name })
                .collect(),
            colours,
            numbers,
            switches: material.switches.into_iter().map(|held| Choice { name: held.name, on: held.on }).collect(),
        })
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
