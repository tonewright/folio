// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What to tell a person about an error.

use anyhow::Error;
use urtext_unreal::Refused;

const MAPPINGS: &str = "Choose the property mappings (.usmap) for this version in the game’s settings";
const PRESET: &str = "Try another engine preset in the game’s settings";

/// Returns an error with its causes. Where a setting of the game may help, that comes first.
pub fn told(error: &Error) -> String {
    match error.chain().find_map(|cause| cause.downcast_ref()) {
        // Nothing else is wrong, so there is nothing to add.
        Some(Refused::NoLayouts) => MAPPINGS.into(),
        Some(Refused::NoLayoutOf(_)) => format!("{MAPPINGS}: {error:#}"),
        Some(Refused::Unsure) => format!("{PRESET}: {error:#}"),
        _ => format!("{error:#}"),
    }
}
