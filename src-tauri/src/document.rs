// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The objects of a package and their properties, as a tree that is read once and shown a part at a time.

use anyhow::{ensure, Result};
use serde::Serialize;
use std::collections::HashMap;
use urtext_unreal::{DataTable, Header, Numbers, Object, Package, Property, Reference, Value};

/// The most nodes of one document. The largest data tables of a game have a few hundred thousand.
const NODES: usize = 4_000_000;
/// The most columns of a table. The game's have fewer than a hundred. What a row states beyond them shows in the tree.
const COLUMNS: usize = 1_000;
/// How many bytes of an array of bytes its value shows.
const BYTES_SHOWN: usize = 32;

/// A node's number in its [`Document`].
pub type Id = u32;

/// Every object of a package. Each node is followed by all that it holds, up to its `end`.
#[derive(Default)]
pub struct Document {
    nodes: Vec<Node>,
    table: Option<Table>,
}

pub struct Node {
    parent: Option<Id>,
    /// The number after its last descendant's.
    end: Id,
    pub name: Box<str>,
    /// The value as text. It is empty for a node that only holds others.
    pub value: Box<str>,
    pub sort: Sort,
}

/// What the value of a node is. The interface has a look for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// An object of the package. The value is its class.
    Object,
    Struct,
    /// An array, a set, a map or the rows of a table. The value is how many elements it has.
    List,
    Number,
    /// `true` or `false`.
    Flag,
    Text,
    Name,
    /// The path of an object of another package.
    Link,
    /// An sRGB colour as `#rrggbbaa`, before the numbers that the file states.
    Colour,
    Empty,
    /// A value that cannot be read. The value says why.
    Unread,
}

/// The rows of a data table, by the names of their properties.
pub struct Table {
    pub columns: Vec<Box<str>>,
    pub rows: Vec<TableRow>,
}

pub struct TableRow {
    pub node: Id,
    /// The columns that the row states, each with its node.
    pub cells: Vec<(usize, Id)>,
}

impl Document {
    pub fn read(package: &Package) -> Result<Self> {
        let mut document = Self::default();
        for object in package.objects() {
            document.object(object)?;
        }
        Ok(document)
    }

    pub fn node(&self, id: Id) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn table(&self) -> Option<&Table> {
        self.table.as_ref()
    }

    /// Whether a node holds others.
    pub fn nested(&self, id: Id) -> bool {
        self.node(id).end > id + 1
    }

    /// Returns the nodes directly inside `parent`, or the package's objects.
    pub fn children(&self, parent: Option<Id>) -> impl Iterator<Item = Id> + '_ {
        let (first, end) = parent
            .map_or((0, self.nodes.len() as Id), |id| (id + 1, self.nodes.get(id as usize).map_or(0, |node| node.end)));
        let next = move |id: Id| (id < end).then_some(id);
        std::iter::successors(next(first), move |&id| next(self.node(id).end))
    }

    /// Returns the nodes whose name or value holds `text`, which is in lower case.
    pub fn matches<'a>(&'a self, text: &'a str) -> impl Iterator<Item = Id> + 'a {
        let holds = move |held: &str| held.to_lowercase().contains(text);
        (0..self.nodes.len() as Id).filter(move |&id| holds(&self.node(id).name) || holds(&self.node(id).value))
    }

    /// Returns the names of the nodes that a node lies in, from the outermost.
    pub fn trail(&self, id: Id) -> Vec<&str> {
        let mut trail: Vec<_> = std::iter::successors(self.node(id).parent, |&id| self.node(id).parent)
            .map(|id| &*self.node(id).name)
            .collect();
        trail.reverse();
        trail
    }

    /// Adds a node, then what `inside` adds within it.
    fn add(
        &mut self,
        parent: Option<Id>,
        name: &str,
        value: &str,
        sort: Sort,
        inside: impl FnOnce(&mut Self, Id) -> Result<()>,
    ) -> Result<Id> {
        ensure!(self.nodes.len() < NODES, "This file has too many properties to show.");
        let id = self.nodes.len() as Id;
        self.nodes.push(Node { parent, end: id + 1, name: name.into(), value: value.into(), sort });
        inside(self, id)?;
        self.nodes[id as usize].end = self.nodes.len() as Id;
        Ok(id)
    }

    fn leaf(&mut self, parent: Id, name: &str, value: &str, sort: Sort) -> Result<()> {
        self.add(Some(parent), name, value, sort, |_, _| Ok(())).map(|_| ())
    }

    fn object(&mut self, object: Object) -> Result<()> {
        let header = object.header();
        self.add(None, &object.name(), object.class().unwrap_or_default(), Sort::Object, |document, id| {
            match object.properties() {
                Ok(held) => document.properties(header, id, &held)?,
                Err(why) => document.leaf(id, "", &why.to_string(), Sort::Unread)?,
            }
            match DataTable::read(object) {
                Ok(Some(table)) => document.rows(header, id, &table),
                Ok(None) => Ok(()),
                Err(why) => document.leaf(id, "Rows", &why.to_string(), Sort::Unread),
            }
        })
        .map(|_| ())
    }

    fn rows(&mut self, header: &Header, parent: Id, table: &DataTable) -> Result<()> {
        let mut nodes = Vec::with_capacity(table.rows.len());
        self.add(Some(parent), "Rows", &table.rows.len().to_string(), Sort::List, |document, id| {
            for row in &table.rows {
                let inside = |document: &mut Self, id| document.properties(header, id, &row.properties);
                nodes.push(document.add(Some(id), &row.name, "", Sort::Struct, inside)?);
            }
            Ok(())
        })?;
        if self.table.is_none() {
            self.table = Some(self.tabulated(nodes));
        }
        Ok(())
    }

    /// Lays rows out as a table, with a column for each property that any of them states.
    fn tabulated(&self, nodes: Vec<Id>) -> Table {
        let mut columns = Vec::new();
        let mut places: HashMap<&str, usize> = HashMap::new();
        let mut rows = Vec::with_capacity(nodes.len());
        for node in nodes {
            let mut cells = Vec::new();
            for cell in self.children(Some(node)) {
                let name = &self.node(cell).name;
                if columns.len() < COLUMNS && !places.contains_key(&**name) {
                    places.insert(name, columns.len());
                    columns.push(name.clone());
                }
                cells.extend(places.get(&**name).map(|&column| (column, cell)));
            }
            rows.push(TableRow { node, cells });
        }
        Table { columns, rows }
    }

    fn properties(&mut self, header: &Header, parent: Id, held: &[Property]) -> Result<()> {
        for property in held {
            match property.index {
                0 => self.value(header, parent, &property.name, &property.value)?,
                index => self.value(header, parent, &format!("{}[{index}]", property.name), &property.value)?,
            }
        }
        Ok(())
    }

    fn list<T>(
        &mut self,
        parent: Id,
        name: &str,
        held: &[T],
        mut element: impl FnMut(&mut Self, Id, usize, &T) -> Result<()>,
    ) -> Result<()> {
        self.add(Some(parent), name, &held.len().to_string(), Sort::List, |document, id| {
            held.iter().enumerate().try_for_each(|(at, value)| element(document, id, at, value))
        })
        .map(|_| ())
    }

    fn value(&mut self, header: &Header, parent: Id, name: &str, value: &Value) -> Result<()> {
        match value {
            Value::Struct(held) => self
                .add(Some(parent), name, "", Sort::Struct, |document, id| document.properties(header, id, held))
                .map(|_| ()),
            Value::Array(held) => self.list(parent, name, held, |document, id, at, value| {
                document.value(header, id, &format!("[{at}]"), value)
            }),
            Value::Map(held) => self.list(parent, name, held, |document, id, at, (key, value)| {
                if let Some((key, ..)) = plain(header, key).filter(|(_, sort)| *sort != Sort::Empty) {
                    return document.value(header, id, &key, value);
                }
                document
                    .add(Some(id), &format!("[{at}]"), "", Sort::Struct, |document, id| {
                        document.value(header, id, "Key", key)?;
                        document.value(header, id, "Value", value)
                    })
                    .map(|_| ())
            }),
            Value::Optional(Some(held)) => self.value(header, parent, name, held),
            Value::Bytes(bytes) => {
                let shown: Vec<_> = bytes.iter().take(BYTES_SHOWN).map(|byte| format!("{byte:02x}")).collect();
                let more = if bytes.len() > BYTES_SHOWN { format!(" … ({} B)", bytes.len()) } else { String::new() };
                self.leaf(parent, name, &(shown.join(" ") + &more), Sort::Number)
            }
            value => match plain(header, value) {
                Some((text, sort)) => self.leaf(parent, name, &text, sort),
                None => self.leaf(parent, name, &format!("{value:?}"), Sort::Unread),
            },
        }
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
        Value::Object(Some(Reference::Imported { package, name, .. })) => (format!("{package}.{name}"), Sort::Link),
        Value::Object(Some(Reference::Exported(n))) => {
            (header.exports().get(*n).map_or(String::new(), |export| header.spelled(export.name).into()), Sort::Name)
        }
        Value::Numbers(held) => numbers(held),
        Value::Guid(guid) => (guid.to_string(), Sort::Name),
        Value::Unread(kind) => (kind.to_string(), Sort::Unread),
        _ => return None,
    })
}

fn numbers(held: &Numbers) -> (String, Sort) {
    if let Some(colour) = colour(held) {
        let hex: String = colour.iter().map(|channel| format!("{channel:02x}")).collect();
        return (format!("#{hex} {}", channels(held).join(", ")), Sort::Colour);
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
    let channel = |linear: f64| {
        let linear = linear.clamp(0., 1.);
        let srgb = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1. / 2.4) - 0.055 };
        (srgb * 255.).round() as u8
    };
    let (r, g, b, a) = (r?, g?, b?, a?);
    Some(match bytes {
        true => [r, g, b, a].map(|n| n as u8),
        false => [channel(r), channel(g), channel(b), (a.clamp(0., 1.) * 255.).round() as u8],
    })
}
