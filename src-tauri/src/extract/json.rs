// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The objects of a package as JSON.

use crate::assets::properties::{name, referred};
use anyhow::{bail, Result};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use urtext_unreal::{DataTable, Header, Numbers, Object, Package, Property, Value};

/// What a value is written as that cannot be read: an object with this one key, which says why.
const UNREAD: &str = "$unread";

/// Returns a list of the package's objects, each with its name, its class, its properties and a data table's rows. Fails if
/// no object can be read.
pub fn written(package: &Package) -> Result<Vec<u8>> {
    let (mut held, mut failure) = (Vec::new(), None);
    for object in package.objects() {
        let one = Held::read(object);
        if let (Err(why), None) = (&one.properties, &one.table) {
            failure.get_or_insert(why.clone());
        }
        held.push(one);
    }
    let read = held.iter().any(|one| one.properties.is_ok() || one.table.is_some());
    match failure {
        Some(why) if !read => bail!(why),
        _ => Ok(serde_json::to_vec_pretty(&held)?),
    }
}

struct Held<'p> {
    header: &'p Header<'p>,
    name: String,
    class: Option<String>,
    properties: Result<Vec<Property<'p>>, String>,
    table: Option<Result<DataTable<'p>, String>>,
}

impl<'p> Held<'p> {
    fn read(object: Object<'p>) -> Self {
        Self {
            header: object.header(),
            name: object.name().into_owned(),
            class: object.class().map(str::to_owned),
            properties: object.properties().map_err(|why| why.to_string()),
            table: DataTable::read(object).map_err(|why| why.to_string()).transpose(),
        }
    }
}

/// Writes that a value cannot be read, and why.
struct Unread<'a>(&'a str);

impl Serialize for Unread<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map([(UNREAD, self.0)])
    }
}

impl Serialize for Held<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let mut map = to.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("class", &self.class)?;
        match &self.properties {
            Ok(held) => map.serialize_entry("properties", &Properties(self.header, held))?,
            Err(why) => map.serialize_entry("properties", &Unread(why))?,
        }
        match &self.table {
            Some(Ok(table)) => map.serialize_entry("rows", &Rows(self.header, table))?,
            Some(Err(why)) => map.serialize_entry("rows", &Unread(why))?,
            None => {}
        }
        map.end()
    }
}

struct Rows<'a>(&'a Header<'a>, &'a DataTable<'a>);

impl Serialize for Rows<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let rows = &self.1.rows;
        to.collect_map(rows.iter().map(|row| (&*row.name, Properties(self.0, &row.properties))))
    }
}

struct Properties<'a>(&'a Header<'a>, &'a [Property<'a>]);

impl Serialize for Properties<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let mut map = to.serialize_map(Some(self.1.len()))?;
        for held in self.1 {
            map.serialize_entry(&name(held), &Written(self.0, &held.value))?;
        }
        map.end()
    }
}

struct Written<'a>(&'a Header<'a>, &'a Value<'a>);

impl Serialize for Written<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self(header, value) = self;
        match value {
            Value::Bool(on) => to.serialize_bool(*on),
            Value::Int(n) => to.serialize_i64(*n),
            Value::Unsigned(n) => to.serialize_u64(*n),
            Value::Float(n) => to.serialize_f32(*n),
            Value::Double(n) => to.serialize_f64(*n),
            Value::Name(text) | Value::Text(text) | Value::Soft(text) => to.serialize_str(text),
            Value::Object(None) | Value::Optional(None) => to.serialize_none(),
            Value::Object(Some(object)) => to.serialize_str(&referred(header, object)),
            Value::Optional(Some(held)) => Written(header, held).serialize(to),
            Value::Numbers(held) => numbers(held, to),
            Value::Guid(guid) => to.collect_str(guid),
            Value::Struct(held) => Properties(header, held).serialize(to),
            Value::Array(held) => to.collect_seq(held.iter().map(|value| Written(header, value))),
            Value::Bytes(bytes) => {
                to.serialize_str(&bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>())
            }
            Value::Map(held) => map(header, held, to),
            Value::Unread(kind) => Unread(kind).serialize(to),
            other => Unread(&format!("{other:?}")).serialize(to),
        }
    }
}

fn numbers<S: Serializer>(held: &Numbers, to: S) -> Result<S::Ok, S::Error> {
    let mut map = to.serialize_map(None)?;
    for (name, n) in held.iter() {
        match held.single() {
            true => map.serialize_entry(name, &(n as f32))?,
            false => map.serialize_entry(name, &n)?,
        }
    }
    map.end()
}

/// Writes a map by its keys if each is text or a number, and else as a list of keys and values.
fn map<S: Serializer>(header: &Header, held: &[(Value, Value)], to: S) -> Result<S::Ok, S::Error> {
    let key = |value: &Value| match value {
        Value::Name(text) | Value::Text(text) | Value::Soft(text) => Some(text.to_string()),
        Value::Int(n) => Some(n.to_string()),
        Value::Unsigned(n) => Some(n.to_string()),
        Value::Object(Some(object)) => Some(referred(header, object)),
        Value::Guid(guid) => Some(guid.to_string()),
        _ => None,
    };
    if let Some(keys) = held.iter().map(|(name, _)| key(name)).collect::<Option<Vec<_>>>() {
        return to.collect_map(keys.into_iter().zip(held).map(|(key, (_, value))| (key, Written(header, value))));
    }
    let mut list = to.serialize_seq(Some(held.len()))?;
    for (key, value) in held {
        list.serialize_element(&Pair { key: Written(header, key), value: Written(header, value) })?;
    }
    list.end()
}

#[derive(serde::Serialize)]
struct Pair<'a> {
    key: Written<'a>,
    value: Written<'a>,
}
