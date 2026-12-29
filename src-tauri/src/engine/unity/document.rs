// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! An object as a document.

use super::classes;
use super::hand::{Hand, Object};
use crate::assets::document::{coloured, Document, Id, Sort};
use anyhow::Result;
use urtext_unity::{Opened, Reference, Struct, Value};

/// The most elements of a list that are shown. A mesh can have millions.
const SHOWN: usize = 20_000;

pub fn read(hand: &mut Hand, object: &Object) -> Result<Document> {
    let (fields, class) = (object.loaded.fields()?, classes::name(object.class));
    let name = match fields.get("m_Name") {
        Some(Value::Text(name)) if !name.is_empty() => name.to_owned(),
        _ => format!("#{}", object.id),
    };
    let mut document = Document::default();
    document.add(None, &name, &class, Sort::Object, |document, id| {
        fields.fields().try_for_each(|(name, value)| add(document, hand, &object.file, id, name, value))
    })?;
    Ok(document)
}

fn add(document: &mut Document, hand: &mut Hand, file: &Opened, parent: Id, name: &str, value: Value) -> Result<()> {
    match value {
        Value::Bool(on) => document.leaf(parent, name, &on.to_string(), Sort::Flag),
        Value::Int(n) => document.leaf(parent, name, &n.to_string(), Sort::Number),
        Value::Unsigned(n) => document.leaf(parent, name, &n.to_string(), Sort::Number),
        Value::Float(n) => document.leaf(parent, name, &n.to_string(), Sort::Number),
        Value::Double(n) => document.leaf(parent, name, &n.to_string(), Sort::Number),
        Value::Text(text) => document.leaf(parent, name, text, Sort::Text),
        Value::Bytes(bytes) => document.bytes(parent, name, bytes),
        Value::Object(None) => document.leaf(parent, name, "", Sort::Empty),
        Value::Object(Some(to)) => {
            let (text, sort) = referred(hand, file, to);
            document.leaf(parent, name, &text, sort)
        }
        Value::Struct(held) => {
            if let Some((text, sort)) = numbers(&held) {
                return document.leaf(parent, name, &text, sort);
            }
            let inside = |document: &mut Document, id| {
                held.fields().try_for_each(|(name, value)| add(document, hand, file, id, name, value))
            };
            document.add(Some(parent), name, "", Sort::Struct, inside).map(|_| ())
        }
        Value::Array(held) => {
            let count = held.len();
            let inside = |document: &mut Document, id| {
                for (at, value) in held.iter().take(SHOWN).enumerate() {
                    match keyed(value) {
                        Some((key, value)) => add(document, hand, file, id, &key, value)?,
                        None => add(document, hand, file, id, &format!("[{at}]"), value)?,
                    }
                }
                if count > SHOWN {
                    document.leaf(id, "…", &format!("+{}", count - SHOWN), Sort::Unread)?;
                }
                Ok(())
            };
            document.add(Some(parent), name, &count.to_string(), Sort::List, inside).map(|_| ())
        }
        Value::Unread(kind) => document.leaf(parent, name, kind, Sort::Unread),
        other => document.leaf(parent, name, &format!("{other:?}"), Sort::Unread),
    }
}

/// Returns what a reference is called, and whether it leads to another asset.
pub fn referred(hand: &mut Hand, file: &Opened, to: Reference) -> (String, Sort) {
    hand.path(file, to).map_or_else(|| (hand.unlisted(file, to), Sort::Name), |path| (path, Sort::Link))
}

/// Returns the key and the value of an element of a map, if the key is a text or a number.
pub fn keyed(value: Value) -> Option<(String, Value)> {
    let Value::Struct(pair) = value else { return None };
    let mut fields = pair.fields();
    let (("first", key), ("second", value), None) = (fields.next()?, fields.next()?, fields.next()) else {
        return None;
    };
    let key = match key {
        Value::Text(text) => text.to_owned(),
        Value::Int(n) => n.to_string(),
        Value::Unsigned(n) => n.to_string(),
        _ => return None,
    };
    Some((key, value))
}

/// Returns the names and the numbers of a struct that holds up to four floats and nothing else.
pub fn floats<'v>(held: &Struct<'v>) -> Option<Vec<(&'v str, f32)>> {
    let mut found = Vec::new();
    for (name, value) in held.fields() {
        let Value::Float(n) = value else { return None };
        if found.len() == 4 {
            return None;
        }
        found.push((name, n));
    }
    (found.len() > 1).then_some(found)
}

/// Returns a vector or a colour as text.
fn numbers(held: &Struct) -> Option<(String, Sort)> {
    let floats = floats(held)?;
    if let [("r", r), ("g", g), ("b", b), ("a", a)] = floats[..] {
        let stated = [r, g, b, a];
        return Some((coloured(shown(stated), &stated.map(|n| n.to_string())), Sort::Colour));
    }
    let text = floats.iter().map(|(name, n)| format!("{name} {n}")).collect::<Vec<_>>().join(", ");
    Some((text, Sort::Number))
}

/// Returns a colour of an object in sRGB, as people choose it in the editor.
pub fn shown(colour: [f32; 4]) -> [u8; 4] {
    colour.map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8)
}

/// Calls `tell` with every reference in a struct, at any depth.
pub fn references(held: &Struct, tell: &mut dyn FnMut(Reference)) {
    held.fields().for_each(|(_, value)| within(value, tell));
}

fn within(value: Value, tell: &mut dyn FnMut(Reference)) {
    match value {
        Value::Object(Some(to)) => tell(to),
        Value::Struct(held) => references(&held, tell),
        // The elements of a packed array are numbers.
        Value::Array(held) if held.packed().is_none() || held.type_name().starts_with("PPtr") => {
            held.iter().for_each(|value| within(value, tell));
        }
        _ => {}
    }
}
