// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The objects of a package as a document.

use super::properties::{name, referred};
use crate::assets::document::{coloured, srgb, Document, Id, Sort};
use anyhow::Result;
use urtext_unreal::{DataTable, Header, Numbers, Object, Package, Property, Reference, Value};

pub fn read(package: &Package) -> Result<Document> {
    let mut document = Document::default();
    for object in package.objects() {
        add(&mut document, object)?;
    }
    Ok(document)
}

fn add(document: &mut Document, object: Object) -> Result<()> {
    let header = object.header();
    document.add(None, &object.name(), object.class().unwrap_or_default(), Sort::Object, |document, id| {
        match object.properties() {
            Ok(held) => properties(document, header, id, &held)?,
            Err(why) => document.leaf(id, "", &why.to_string(), Sort::Unread)?,
        }
        match DataTable::read(object) {
            Ok(Some(table)) => rows(document, header, id, &table),
            Ok(None) => Ok(()),
            Err(why) => document.leaf(id, "Rows", &why.to_string(), Sort::Unread),
        }
    })?;
    Ok(())
}

fn rows(document: &mut Document, header: &Header, parent: Id, table: &DataTable) -> Result<()> {
    let mut nodes = Vec::with_capacity(table.rows.len());
    document.list(parent, "Rows", table.rows.len(), |document, id, at| {
        let row = &table.rows[at];
        let inside = |document: &mut Document, id| properties(document, header, id, &row.properties);
        nodes.push(document.add(Some(id), &row.name, "", Sort::Struct, inside)?);
        Ok(())
    })?;
    document.tabulate(nodes);
    Ok(())
}

fn properties(document: &mut Document, header: &Header, parent: Id, held: &[Property]) -> Result<()> {
    held.iter().try_for_each(|property| add_value(document, header, parent, &name(property), &property.value))
}

fn add_value(document: &mut Document, header: &Header, parent: Id, name: &str, value: &Value) -> Result<()> {
    match value {
        Value::Struct(held) => {
            let inside = |document: &mut Document, id| properties(document, header, id, held);
            document.add(Some(parent), name, "", Sort::Struct, inside).map(|_| ())
        }
        Value::Array(held) => document.list(parent, name, held.len(), |document, id, at| {
            add_value(document, header, id, &format!("[{at}]"), &held[at])
        }),
        Value::Map(held) => document.list(parent, name, held.len(), |document, id, at| {
            let (key, value) = &held[at];
            if let Some((key, ..)) = plain(header, key).filter(|(_, sort)| *sort != Sort::Empty) {
                return add_value(document, header, id, &key, value);
            }
            let pair = |document: &mut Document, id| {
                add_value(document, header, id, "Key", key)?;
                add_value(document, header, id, "Value", value)
            };
            document.add(Some(id), &format!("[{at}]"), "", Sort::Struct, pair).map(|_| ())
        }),
        Value::Optional(Some(held)) => add_value(document, header, parent, name, held),
        Value::Bytes(bytes) => document.bytes(parent, name, bytes),
        value => match plain(header, value) {
            Some((text, sort)) => document.leaf(parent, name, &text, sort),
            None => document.leaf(parent, name, &format!("{value:?}"), Sort::Unread),
        },
    }
}

/// Returns a value that holds no others as text, or `None` for one that does.
fn plain(header: &Header, value: &Value) -> Option<(String, Sort)> {
    Some(match value {
        Value::Bool(on) => (on.to_string(), Sort::Flag),
        Value::Int(n) => (n.to_string(), Sort::Number),
        Value::Unsigned(n) => (n.to_string(), Sort::Number),
        Value::Float(n) => (n.to_string(), Sort::Number),
        Value::Double(n) => (n.to_string(), Sort::Number),
        Value::Name(text) => (text.to_string(), Sort::Name),
        Value::Text(text) => (text.to_string(), Sort::Text),
        Value::Soft(path) if path.is_empty() || path == "None" => (String::new(), Sort::Empty),
        Value::Soft(path) => (path.to_string(), Sort::Link),
        Value::Object(None) | Value::Optional(None) => (String::new(), Sort::Empty),
        Value::Object(Some(object)) => {
            let sort = if matches!(object, Reference::Imported { .. }) { Sort::Link } else { Sort::Name };
            (referred(header, object), sort)
        }
        Value::Numbers(held) => numbers(held),
        Value::Guid(guid) => (guid.to_string(), Sort::Name),
        Value::Unread(kind) => (kind.to_string(), Sort::Unread),
        _ => return None,
    })
}

fn numbers(held: &Numbers) -> (String, Sort) {
    if let Some(colour) = colour(held) {
        return (coloured(colour, &channels(held)), Sort::Colour);
    }
    (held.iter().map(|(name, n)| format!("{name} {}", spelled(held, n))).collect::<Vec<_>>().join(", "), Sort::Number)
}

/// Writes one of the numbers of `held` with no more digits than it was stored with.
fn spelled(held: &Numbers, n: f64) -> String {
    if held.single() {
        (n as f32).to_string()
    } else {
        n.to_string()
    }
}

/// Returns the red, green, blue and alpha of a colour as the file states them.
pub fn channels(held: &Numbers) -> Vec<String> {
    ["R", "G", "B", "A"].iter().filter_map(|name| held.get(name).map(|n| spelled(held, n))).collect()
}

/// Returns a colour in sRGB, or `None` for numbers that are none. The engine stores linear colours as floats and others as
/// bytes.
pub fn colour(held: &Numbers) -> Option<[u8; 4]> {
    let [r, g, b, a] = ["R", "G", "B", "A"].map(|name| held.get(name));
    let bytes = held.iter().next().is_some_and(|(name, _)| name == "B");
    let colour = [r?, g?, b?, a?];
    Some(if bytes { colour.map(|n| n as u8) } else { srgb(colour) })
}
