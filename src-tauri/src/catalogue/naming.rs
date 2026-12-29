// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What the paths of a game's files say, which each engine knows of its own.

use crate::kind::Kind;

pub trait Naming: Sync {
    /// Whether a file is an asset, which the engine made and has a reader for.
    fn is_asset(&self, path: &str) -> bool;

    /// The kind of a file if its path tells it, or `None` if it has to be opened.
    fn kind(&self, path: &str) -> Option<Kind>;

    /// Returns each file that `path` is stored in with its path: the file itself under an empty name, then each other that
    /// an asset can have, under the end of its name.
    fn stored(&self, path: &str) -> Vec<(&'static str, String)>;

    /// Returns the paths of the assets that a file may be a part of. A part is not listed beside its asset.
    fn wholes(&self, path: &str) -> Vec<String>;

    /// Returns the path of an asset with another `extension` in the place of its own, or `None` if another asset beside it
    /// could take that name too.
    fn converted(&self, path: &str, extension: &str) -> Option<String>;
}
