// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The presets a profile can choose. To support a game that no preset opens, add a row here: its engine, set for how
//! the game's files differ, which is in the engine's folder, as in `unreal/games.rs`. An engine of its own is a folder beside this file that implements [`Engine`],
//! and the settings it needs are in `src/settings/engines.js`.

use super::unity::Unity;
use super::unreal::{games, Unreal};
use super::Engine;
use anyhow::{Context, Result};
use serde::Serialize;

#[derive(Serialize)]
pub struct Preset {
    /// What a profile stores. It never changes.
    pub id: &'static str,
    /// The name that a person chooses it by.
    name: &'static str,
    /// The engine's name in `src/settings/engines.js`, which has the settings that a person sees for it.
    pub engine: &'static str,
    #[serde(skip)]
    pub opens: &'static dyn Engine,
}

/// Every preset, in the order in which they are listed. The first is that of a new profile.
pub const PRESETS: [Preset; 4] = [
    Preset { id: "stock", name: "Most Unreal Engine games", engine: "unreal", opens: &Unreal::STOCK },
    Preset { id: "ue4", name: "Unreal Engine 4.26 / 4.27", engine: "unreal", opens: &games::UNSTATED },
    Preset { id: "kuro", name: "Wuthering Waves", engine: "unreal", opens: &games::KURO },
    Preset { id: "unity", name: "Unity 2019 or later", engine: "unity", opens: &Unity },
];

/// Returns the preset that a profile names.
pub fn preset(id: &str) -> Result<&'static Preset> {
    let missing = "This version of Folio does not have the game’s engine preset. Choose another in its settings.";
    PRESETS.iter().find(|preset| preset.id == id).context(missing)
}
