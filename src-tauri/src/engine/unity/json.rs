// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An object as JSON.

use super::classes;
use super::document::{keyed, referred};
use super::hand::{Hand, Object};
use crate::assets::json::{Hex, Unread};
use anyhow::Result;
use serde::{Serialize, Serializer};
use std::cell::RefCell;
use urtext_unity::{Array, Opened, Struct, Value};

/// Returns a list of the one object, with its number, its class and its properties.
pub fn written(hand: &mut Hand, object: &Object) -> Result<Vec<u8>> {
    let fields = object.loaded.fields()?;
    let from = From { hand: RefCell::new(hand), file: &object.file };
    let held = Held { id: object.id, class: &classes::name(object.class), properties: Fields(&from, fields) };
    Ok(serde_json::to_vec_pretty(&[held])?)
}

/// Where the references of a value lead from.
struct From<'a, 'h, 'g> {
    hand: RefCell<&'h mut Hand<'g>>,
    file: &'a Opened,
}

#[derive(serde::Serialize)]
struct Held<'a, 'h, 'g> {
    id: i64,
    class: &'a str,
    properties: Fields<'a, 'h, 'g>,
}

struct Fields<'a, 'h, 'g>(&'a From<'a, 'h, 'g>, Struct<'a>);
struct List<'a, 'h, 'g>(&'a From<'a, 'h, 'g>, Array<'a>);
struct Written<'a, 'h, 'g>(&'a From<'a, 'h, 'g>, Value<'a>);

impl Serialize for Fields<'_, '_, '_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map(self.1.fields().map(|(name, value)| (name, Written(self.0, value))))
    }
}

impl Serialize for List<'_, '_, '_> {
    /// Writes a map by its keys if each is a text or a number.
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self(from, held) = self;
        if !held.is_empty() && held.iter().all(|value| keyed(value).is_some()) {
            return to.collect_map(held.iter().filter_map(keyed).map(|(key, value)| (key, Written(from, value))));
        }
        to.collect_seq(held.iter().map(|value| Written(from, value)))
    }
}

impl Serialize for Written<'_, '_, '_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self(from, value) = self;
        match value {
            Value::Bool(on) => to.serialize_bool(*on),
            Value::Int(n) => to.serialize_i64(*n),
            Value::Unsigned(n) => to.serialize_u64(*n),
            Value::Float(n) => to.serialize_f32(*n),
            Value::Double(n) => to.serialize_f64(*n),
            Value::Text(text) => to.serialize_str(text),
            Value::Bytes(bytes) => Hex(bytes).serialize(to),
            Value::Object(None) => to.serialize_none(),
            Value::Object(Some(held)) => to.serialize_str(&referred(&mut from.hand.borrow_mut(), from.file, *held).0),
            Value::Struct(held) => Fields(from, *held).serialize(to),
            Value::Array(held) => List(from, *held).serialize(to),
            Value::Unread(kind) => Unread(kind).serialize(to),
            other => Unread(&format!("{other:?}")).serialize(to),
        }
    }
}
