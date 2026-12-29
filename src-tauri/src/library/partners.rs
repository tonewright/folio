// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Finds the animations that move a model, and the models that an animation moves.

use super::kinds::SORTED;
use super::{File, Library};
use crate::assets::motion::Rig;
use crate::catalogue::Query;
use crate::engine::size;
use crate::hands::each_with;
use crate::kind::Kind;
use anyhow::Result;
use serde::Serialize;

/// What fits a model or an animation.
#[derive(Default, Serialize)]
pub struct Partners {
    /// The nearest first.
    pub paths: Vec<String>,
    /// The index of the one to show first: the nearest model, or the largest animation, as many are of a single pose.
    pub first: usize,
}

impl Library {
    /// Returns the animations that were made for the model `file`, or of the models that the animation `file`
    /// was made for. They are looked for in the folder of `file` and then in each above it, up to the first with too many
    /// files to open. So the nearest come first, and those of a game that keeps them far apart are not found.
    pub fn partners(&self, file: &File) -> Result<Partners> {
        let own = self.asset(file, |reader, path| Ok((reader.kind(path)?, reader.rig(path)?)))?;
        let (wanted, rig) = match own {
            (Kind::Mesh, Some(rig)) => (Kind::Animation, rig),
            (Kind::Animation, Some(rig)) => (Kind::Mesh, rig),
            _ => return Ok(Partners::default()),
        };
        let fits = |other: &Rig| match wanted {
            Kind::Animation => other.moves(&rig),
            _ => rig.moves(other),
        };
        let (mut found, mut seen, mut folder) = (Partners::default(), None, file.path.as_str());
        let mut most = 0;
        while let Some(at) = folder.trim_end_matches('/').rfind('/') {
            folder = &folder[..at + 1];
            let query = Query { folder: folder.into(), kind: Some(wanted), ..Query::default() };
            if !self.can_sort(&query) {
                break;
            }
            let rows = self.every(&query);
            let paths = rows.iter().map(|&row| self.path(row));
            // Those of the folder below were looked at before.
            let paths: Vec<_> = paths.filter(|path| seen.is_none_or(|seen| !path.starts_with(seen))).collect();
            if paths.len() > SORTED {
                break;
            }
            let fit = each_with(
                &paths,
                || self.game.reader(),
                |reader, path| {
                    reader.rig(path).ok().flatten().filter(&fits)?;
                    Some(if wanted == Kind::Animation { size(self.game(), path, &mut **reader) } else { 0 })
                },
            );
            for (path, size) in paths.into_iter().zip(fit).filter_map(|(path, size)| Some((path, size?))) {
                if size > most {
                    (most, found.first) = (size, found.paths.len());
                }
                found.paths.push(path);
            }
            seen = Some(folder);
        }
        Ok(found)
    }
}
