// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The objects of a file and their properties, as a tree that is read once and shown a part at a time. An engine adds the
//! nodes in the order that a person reads them.

use crate::fault::Fault;
use anyhow::{ensure, Result};
use serde::Serialize;
use std::collections::HashMap;

/// The most nodes of one document. The largest data tables of a game have a few hundred thousand.
const NODES: usize = 4_000_000;
/// The most columns of a table. The game's have fewer than a hundred. What a row states beyond them shows in the tree.
const COLUMNS: usize = 1_000;
/// How many bytes of an array of bytes its value shows.
const BYTES_SHOWN: usize = 32;

/// A node's number in its [`Document`].
pub type Id = u32;

/// Every object of a file. Each node is followed by all that it holds, up to its `end`.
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
    /// An object of the file. The value is its class.
    Object,
    Struct,
    /// An array, a set, a map or the rows of a table. The value is how many elements it has.
    List,
    Number,
    /// `true` or `false`.
    Flag,
    Text,
    Name,
    /// What another file holds. The value is the engine's name for it.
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

    /// Returns the nodes directly inside `parent`, or the file's objects.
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
    pub fn add(
        &mut self,
        parent: Option<Id>,
        name: &str,
        value: &str,
        sort: Sort,
        inside: impl FnOnce(&mut Self, Id) -> Result<()>,
    ) -> Result<Id> {
        ensure!(self.nodes.len() < NODES, Fault::ManyProperties);
        let id = self.nodes.len() as Id;
        self.nodes.push(Node { parent, end: id + 1, name: name.into(), value: value.into(), sort });
        inside(self, id)?;
        self.nodes[id as usize].end = self.nodes.len() as Id;
        Ok(id)
    }

    /// Adds a node that holds no others.
    pub fn leaf(&mut self, parent: Id, name: &str, value: &str, sort: Sort) -> Result<()> {
        self.add(Some(parent), name, value, sort, |_, _| Ok(())).map(|_| ())
    }

    /// Adds a node that shows the first of `bytes`, and how many there are.
    pub fn bytes(&mut self, parent: Id, name: &str, bytes: &[u8]) -> Result<()> {
        let shown: Vec<_> = bytes.iter().take(BYTES_SHOWN).map(|byte| format!("{byte:02x}")).collect();
        let more = if bytes.len() > BYTES_SHOWN { format!(" … ({} B)", bytes.len()) } else { String::new() };
        self.leaf(parent, name, &(shown.join(" ") + &more), Sort::Number)
    }

    /// Adds a list, of whose `count` elements `element` adds each.
    pub fn list(
        &mut self,
        parent: Id,
        name: &str,
        count: usize,
        mut element: impl FnMut(&mut Self, Id, usize) -> Result<()>,
    ) -> Result<()> {
        self.add(Some(parent), name, &count.to_string(), Sort::List, |document, id| {
            (0..count).try_for_each(|at| element(document, id, at))
        })
        .map(|_| ())
    }

    /// Lays the rows at `nodes` out as the document's table, unless it has one.
    pub fn tabulate(&mut self, nodes: Vec<Id>) {
        if self.table.is_none() {
            self.table = Some(self.tabulated(nodes));
        }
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
}

/// Returns a colour in sRGB from one in linear light, as an engine keeps it.
pub fn srgb([r, g, b, a]: [f64; 4]) -> [u8; 4] {
    let channel = |linear: f64| {
        let linear = linear.clamp(0., 1.);
        let srgb = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1. / 2.4) - 0.055 };
        (srgb * 255.).round() as u8
    };
    [channel(r), channel(g), channel(b), (a.clamp(0., 1.) * 255.).round() as u8]
}

/// Returns the value of a [`Sort::Colour`]: the colour, and the numbers as the file states them.
pub fn coloured(colour: [u8; 4], stated: &[String]) -> String {
    let hex: String = colour.iter().map(|channel| format!("{channel:02x}")).collect();
    format!("#{hex} {}", stated.join(", "))
}
