// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What a person chose to extract, as a list of files.

use crate::catalogue::{Query, Row};
use crate::hands::each;
use crate::library::{File, Library};
use crate::names::stored;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::{Game, OnDisk};

/// How many files one thread measures at a time.
const MEASURED: usize = 4096;

/// One thing to extract.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pick {
    File(File),
    /// Every file that a query finds but for those at the paths in `except`. With no words and no kind it is a whole folder,
    /// or a whole archive.
    Files {
        query: Query,
        #[serde(default)]
        except: Vec<String>,
    },
}

/// A file, and the archive to read it from if the game reads it in another version.
type Version = (Option<usize>, Row);

/// The files of one archive that the game reads in another version, or with no archive those it does read.
pub struct Group {
    pub archive: Option<usize>,
    pub paths: Vec<String>,
}

/// How much there is to extract.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Amount {
    pub files: usize,
    /// The size of the original files, packages with all their parts.
    pub bytes: u64,
}

/// How much several picks are. `total` counts each file once, though two picks may name it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Measured {
    pub total: Amount,
    pub picks: Vec<Amount>,
}

fn versions(library: &Library, pick: &Pick) -> Result<Vec<Version>> {
    match pick {
        Pick::File(file) => {
            let row = library.row(file)?;
            Ok(vec![(library.apart(file.archive, row), row)])
        }
        Pick::Files { query, except } => {
            let row = |path: &String| library.row(&File { path: path.clone(), archive: query.archive });
            let except = except.iter().map(row).collect::<Result<HashSet<_>>>()?;
            let rows = library.every(query);
            let left = rows.iter().filter(|row| !except.contains(row));
            Ok(left.map(|&row| (library.apart(query.archive, row), row)).collect())
        }
    }
}

/// Returns each file once, sorted by archive. Where two picks name versions of one file, the later one counts.
fn chosen(picks: impl IntoIterator<Item = Vec<Version>>) -> Vec<Version> {
    let versions: BTreeMap<_, _> = picks.into_iter().flatten().map(|(archive, row)| (row, archive)).collect();
    let mut chosen: Vec<_> = versions.into_iter().map(|(row, archive)| (archive, row)).collect();
    chosen.sort_unstable();
    chosen
}

/// Returns the files that `picks` name, each once.
pub fn files(library: &Library, picks: &[Pick]) -> Result<Vec<Group>> {
    let picks = picks.iter().map(|pick| versions(library, pick)).collect::<Result<Vec<_>>>()?;
    let path = |&(_, row): &Version| library.path(row);
    let groups = chosen(picks);
    let groups = groups.chunk_by(|a, b| a.0 == b.0);
    Ok(groups.map(|group| Group { archive: group[0].0, paths: group.iter().map(path).collect() }).collect())
}

pub fn measure(library: &Library, picks: &[Pick]) -> Result<Measured> {
    let picks = picks.iter().map(|pick| versions(library, pick)).collect::<Result<Vec<_>>>()?;
    let mut all = picks.concat();
    all.sort_unstable();
    all.dedup();
    let mut sizes = HashMap::with_capacity(all.len());
    for group in all.chunk_by(|a, b| a.0 == b.0) {
        let source = library.source_of(group[0].0)?;
        let pieces: Vec<_> = group.chunks(MEASURED).collect();
        let measured = each(&pieces, |piece| {
            let mut reader = Reader::default();
            piece.iter().map(|&(_, row)| size(&source, &library.path(row), &mut reader)).collect::<Vec<_>>()
        });
        sizes.extend(group.iter().copied().zip(measured.into_iter().flatten()));
    }
    let amount = |files: &[Version]| Amount { files: files.len(), bytes: files.iter().map(|file| sizes[file]).sum() };
    let each = picks.iter().map(|files| amount(files)).collect();
    Ok(Measured { total: amount(&chosen(picks)), picks: each })
}

fn size(game: &Game<OnDisk>, path: &str, reader: &mut Reader) -> u64 {
    stored(path).map(|(_, path)| game.files().member(&path, reader).ok().flatten().map_or(0, |held| held.len())).sum()
}
