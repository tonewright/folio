// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Path search over a mounted game.

use serde::Serialize;
use std::sync::Mutex;

/// How many result sets are kept for later queries.
const KEPT: usize = 3;

/// One page of the paths that match a query.
#[derive(Serialize)]
pub struct Page<'a> {
    /// The number of matches on all pages.
    pub count: usize,
    pub paths: Vec<&'a str>,
}

/// The sorted paths of a game's files, with the results of the latest queries.
pub struct Paths {
    all: Vec<String>,
    recent: Mutex<Vec<Matches>>,
}

/// The rows of [`Paths::all`] that match a query.
struct Matches {
    packages: bool,
    query: String,
    rows: Vec<usize>,
}

impl Paths {
    pub fn new(mut all: Vec<String>) -> Self {
        all.sort_unstable();
        Self { all, recent: Mutex::default() }
    }

    pub fn all(&self) -> &[String] {
        &self.all
    }

    /// Returns at most `limit` matches, from match `offset` on. A path matches if it holds every word of `query`, in any order
    /// and in either case. `packages` leaves out files that are not packages.
    pub fn search(&self, query: &str, packages: bool, offset: usize, limit: usize) -> Page<'_> {
        let query = query.trim().replace('\\', "/").to_lowercase();
        if query.is_empty() && !packages {
            return Page {
                count: self.all.len(),
                paths: self.all.iter().skip(offset).take(limit).map(String::as_str).collect(),
            };
        }
        let mut recent = self.recent.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(at) = recent.iter().position(|m| m.packages == packages && m.query == query) {
            let hit = recent.remove(at);
            recent.push(hit);
        } else {
            let rows = self.scan(&query, packages, &recent);
            if recent.len() >= KEPT {
                recent.remove(0);
            }
            recent.push(Matches { packages, query, rows });
        }
        let rows = &recent[recent.len() - 1].rows;
        Page {
            count: rows.len(),
            paths: rows.iter().skip(offset).take(limit).map(|&row| self.all[row].as_str()).collect(),
        }
    }

    /// Finds the rows that match. While a person types, each query extends the last, so its rows are among the last's.
    fn scan(&self, query: &str, packages: bool, recent: &[Matches]) -> Vec<usize> {
        let words: Vec<_> = query.split_whitespace().collect();
        let mut lower = String::new();
        let keep = |&row: &usize| {
            let path = &self.all[row];
            if packages && !is_package(path) {
                return false;
            }
            if words.is_empty() {
                return true;
            }
            lower.clear();
            if path.is_ascii() {
                lower.push_str(path);
                lower.make_ascii_lowercase();
            } else {
                lower.push_str(&path.to_lowercase());
            }
            words.iter().all(|word| lower.contains(word))
        };
        let wider = recent.iter().filter(|m| (!m.packages || packages) && query.starts_with(&m.query));
        match wider.min_by_key(|m| m.rows.len()) {
            Some(wider) => wider.rows.iter().copied().filter(keep).collect(),
            None => (0..self.all.len()).filter(keep).collect(),
        }
    }
}

/// Whether `path` is a package, by its extension. `test/paths.json` holds this and [`Paths::search`] to the answers of
/// `src/paths.js`.
pub fn is_package(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("uasset") || ext.eq_ignore_ascii_case("umap"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> Paths {
        let art = (0..100).flat_map(|n| ["uasset", "uexp"].map(|ext| format!("Game/Art/T_{n:03}.{ext}")));
        Paths::new(art.chain(["Game/Maps/Élan.umap".into(), "Game/Config.ini".into()]).collect())
    }

    #[test]
    fn a_path_matches_every_word_in_any_order_and_case() {
        let paths = paths();
        for (query, packages, count) in [
            ("", false, 202),
            ("", true, 101),
            ("ART", false, 200),
            ("t_01 art", false, 20),
            ("t_01 art", true, 10),
            (r"Game\Art\T_01", true, 10),
            ("élan", true, 1),
            ("config", true, 0),
        ] {
            assert_eq!(paths.search(query, packages, 0, 1).count, count, "{query} {packages}");
        }
    }

    #[test]
    fn the_interface_answers_alike() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../test/paths.json")).unwrap();
        for case in cases["packages"].as_array().unwrap() {
            assert_eq!(is_package(case[0].as_str().unwrap()), case[1], "{case}");
        }
        for case in cases["matches"].as_array().unwrap() {
            let paths = Paths::new(vec![case[0].as_str().unwrap().into()]);
            let count = paths.search(case[1].as_str().unwrap(), false, 0, 1).count;
            assert_eq!(count == 1, case[2], "{case}");
        }
    }

    #[test]
    fn a_page_starts_at_its_offset() {
        let paths = paths();
        let page = paths.search("art", false, 160, 80);
        assert_eq!((page.count, page.paths.len(), page.paths[0]), (200, 40, "Game/Art/T_080.uasset"));
        assert_eq!(paths.search("", false, 160, 80).paths.len(), 42);
    }

    #[test]
    fn a_kept_result_never_changes_a_later_answer() {
        let paths = paths();
        for (query, packages) in
            [("t", true), ("t_0", false), ("t_0", true), ("t_09", false), ("t", false), ("t_0", true)]
        {
            assert_eq!(
                paths.search(query, packages, 0, 80).paths,
                self::paths().search(query, packages, 0, 80).paths,
                "{query} {packages}"
            );
        }
    }
}
