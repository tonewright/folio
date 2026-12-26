// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The properties of a package, a page at a time.

use super::Link;
use crate::document::{Document, Id, Sort, Table, TableRow};
use crate::library::{File, Library};
use anyhow::{Context, Result};
use serde::Serialize;
use std::sync::Arc;
use urtext_unreal::Worker;

/// A page of nodes, and how many there are on all pages.
#[derive(Debug, Serialize)]
pub struct Nodes {
    pub count: usize,
    pub nodes: Vec<Shown>,
}

/// A node of a [`Document`].
#[derive(Debug, Serialize)]
pub struct Shown {
    pub id: Id,
    pub name: String,
    pub value: String,
    pub sort: Sort,
    pub nested: bool,
    /// Where the package that the value names is mounted, if it is.
    pub path: Option<String>,
    /// For a search, the names of the nodes it lies in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub trail: Vec<String>,
}

/// The shape of a data table.
#[derive(Debug, Serialize)]
pub struct Columns {
    pub columns: Vec<String>,
    pub count: usize,
}

/// A page of a data table's rows, and how many rows match on all pages.
#[derive(Debug, Serialize)]
pub struct Rows {
    pub count: usize,
    pub rows: Vec<Cells>,
}

#[derive(Debug, Serialize)]
pub struct Cells {
    pub name: String,
    /// One for each column, or `None` where the row does not state it.
    pub cells: Vec<Option<Shown>>,
}

impl Library {
    fn document(&self, file: &File) -> Result<Arc<Document>> {
        self.documents.get(file, || {
            let source = self.source(file)?;
            let mut worker = Worker::default();
            let loaded = source.package(&file.path, &mut worker)?.context("This file is not mounted.")?.load()?;
            Document::read(&loaded.package)
        })
    }

    fn shown(&self, document: &Document, id: Id) -> Shown {
        let node = document.node(id);
        let link = (node.sort == Sort::Link).then(|| self.link(&node.value));
        Shown {
            id,
            name: node.name.to_string(),
            value: node.value.to_string(),
            sort: node.sort,
            nested: document.nested(id),
            path: link.and_then(|Link { path, .. }| path),
            trail: Vec::new(),
        }
    }

    /// Returns the nodes inside `parent`, or the objects of the package. If `text` is not empty, it returns every node
    /// whose name or value holds it instead.
    pub fn nodes(&self, file: &File, parent: Option<Id>, text: &str, offset: usize, limit: usize) -> Result<Nodes> {
        let document = self.document(file)?;
        let text = text.trim().to_lowercase();
        let ids: Vec<_> = match text.is_empty() {
            true => document.children(parent).collect(),
            false => document.matches(&text).collect(),
        };
        let nodes = ids.iter().skip(offset).take(limit).map(|&id| {
            let mut shown = self.shown(&document, id);
            if !text.is_empty() {
                shown.trail = document.trail(id).into_iter().map(str::to_owned).collect();
            }
            shown
        });
        Ok(Nodes { count: ids.len(), nodes: nodes.collect() })
    }

    pub fn table(&self, file: &File) -> Result<Columns> {
        let document = self.document(file)?;
        let table = document.table().context("This table cannot be read.")?;
        Ok(Columns { columns: table.columns.iter().map(|name| name.to_string()).collect(), count: table.rows.len() })
    }

    /// Returns the rows of a data table whose name or any cell holds `text`.
    pub fn rows(&self, file: &File, text: &str, offset: usize, limit: usize) -> Result<Rows> {
        let document = self.document(file)?;
        let table = document.table().context("This table cannot be read.")?;
        let rows = matching(&document, table, &text.trim().to_lowercase());
        let cells = |row: &&TableRow| {
            let mut cells: Vec<_> = table.columns.iter().map(|_| None).collect();
            row.cells.iter().for_each(|&(column, id)| cells[column] = Some(self.shown(&document, id)));
            Cells { name: document.node(row.node).name.to_string(), cells }
        };
        Ok(Rows { count: rows.len(), rows: rows.iter().skip(offset).take(limit).map(cells).collect() })
    }
}

fn matching<'a>(document: &Document, table: &'a Table, text: &str) -> Vec<&'a TableRow> {
    let holds = |held: &str| held.to_lowercase().contains(text);
    let rows = table.rows.iter().filter(|row| {
        text.is_empty()
            || holds(&document.node(row.node).name)
            || row.cells.iter().any(|&(_, cell)| holds(&document.node(cell).value))
    });
    rows.collect()
}
