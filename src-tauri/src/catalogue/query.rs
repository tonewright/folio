// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Search over the files below a folder.

use super::{Catalogue, Row};
use crate::kind::Kind;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, PoisonError};

/// How many results are kept for later queries.
const KEPT: usize = 3;

/// Which files to find.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Query {
    /// The archive to look in, or `None` for the files the game sees.
    pub archive: Option<usize>,
    /// The folder to look below. It is empty or ends in a slash.
    pub folder: String,
    /// A path matches if it holds each of these words, in any order and in either case.
    pub text: String,
    pub kind: Option<Kind>,
}

/// One page of the files that match a [`Query`].
#[derive(Debug, Serialize)]
pub struct Page {
    /// The number of matches on all pages.
    pub count: usize,
    pub paths: Vec<String>,
}

/// The results of the latest queries, the last one last.
#[derive(Default)]
pub struct Recent(Mutex<Vec<(Query, Arc<Vec<Row>>)>>);

impl Recent {
    /// Returns the result of `query`, or else the smallest result of a query that is no narrower.
    fn nearest(&self, query: &Query) -> (bool, Option<Arc<Vec<Row>>>) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = held.iter().position(|(other, _)| other == query) {
            let hit = held.remove(at);
            held.push(hit);
            return (true, held.last().map(|(_, rows)| rows.clone()));
        }
        // While a person types, each query extends the last.
        let wider = held.iter().filter(|(other, _)| {
            other.archive == query.archive
                && other.folder == query.folder
                && (other.kind.is_none() || other.kind == query.kind)
                && query.text.starts_with(&other.text)
        });
        (false, wider.map(|(_, rows)| rows).min_by_key(|rows| rows.len()).cloned())
    }

    fn keep(&self, query: Query, rows: Arc<Vec<Row>>) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if held.len() >= KEPT {
            held.remove(0);
        }
        held.push((query, rows));
    }
}

impl Catalogue {
    /// Returns the rows that match `query`. `kind_of` is asked for the kind of a file only if the query names one.
    pub fn find(&self, query: &Query, kind_of: impl FnOnce(&[Row]) -> Vec<Kind>) -> Arc<Vec<Row>> {
        let query = Query { text: query.text.trim().replace('\\', "/").to_lowercase(), ..query.clone() };
        let (exact, near) = self.recent.nearest(&query);
        if let (true, Some(rows)) = (exact, &near) {
            return rows.clone();
        }
        let from = near.as_ref().map_or_else(|| self.under(&query), |rows| rows.as_slice());
        let mut rows = if query.text.is_empty() { from.to_vec() } else { self.matching(from, &query.text) };
        if let Some(kind) = query.kind {
            let mut kinds = kind_of(&rows).into_iter();
            rows.retain(|_| kinds.next() == Some(kind));
        }
        let rows = Arc::new(rows);
        self.recent.keep(query, rows.clone());
        rows
    }

    /// Returns every row below the folder of `query`, whatever else it asks.
    pub fn under(&self, query: &Query) -> &[Row] {
        self.within(query.archive, self.below(&query.folder))
    }

    /// Returns the place of the file at `path` among `rows`, which are in order.
    pub fn place(&self, rows: &[Row], path: &str) -> Option<usize> {
        rows.binary_search(&self.row(path)?).ok()
    }

    pub fn page(&self, rows: &[Row], offset: usize, limit: usize) -> Page {
        Page { count: rows.len(), paths: rows.iter().skip(offset).take(limit).map(|&row| self.path(row)).collect() }
    }

    fn matching(&self, rows: &[Row], text: &str) -> Vec<Row> {
        let words: Vec<_> = text.split_whitespace().collect();
        let (mut lower, mut folder, mut length) = (String::new(), u32::MAX, 0);
        let add = |lower: &mut String, text: &str| match text.is_ascii() {
            true => lower.extend(text.bytes().map(|byte| char::from(byte.to_ascii_lowercase()))),
            false => lower.push_str(&text.to_lowercase()),
        };
        let keep = |row: &Row| {
            let file = &self.files[*row as usize];
            if file.folder != folder {
                folder = file.folder;
                lower.clear();
                add(&mut lower, &self.folders[folder as usize].path);
                length = lower.len();
            }
            lower.truncate(length);
            add(&mut lower, &file.name);
            words.iter().all(|word| lower.contains(word))
        };
        rows.iter().copied().filter(keep).collect()
    }
}
