// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The engine presets a profile can choose.

use serde::{Deserialize, Serialize};
use std::path::Path;
use urtext_unreal::{assets::Frozen, Departures, PakDepartures};

/// The object version of Unreal Engine 4.26 and 4.27, for packages that do not state their own.
const UE4: i32 = 522;

/// How a game's files differ from the stock engine's. The interface names each in `src/settings/profile-fields.jsx`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    #[default]
    Stock,
    /// Unreal Engine 4.26 or 4.27, where packages leave out their version.
    Ue4,
    /// Wuthering Waves, whose UE4 build changes both the pak index and the packages.
    Kuro,
}

impl Engine {
    pub fn paks(self) -> PakDepartures {
        match self {
            Self::Stock | Self::Ue4 => PakDepartures::STOCK,
            Self::Kuro => {
                PakDepartures { version: Some(12), bits_reordered: true, partly_encrypted: true, size_first: true }
            }
        }
    }

    /// Whether the game reads another folder in the place of `folder`. Wuthering Waves can have its textures twice, in
    /// folders that end with `HD` and `UHD`, and loads one of the two. Folio reads the larger ones.
    pub fn passes_over(self, folder: &Path) -> bool {
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        let small = name.len().checked_sub(2).and_then(|at| name.split_at_checked(at));
        self == Self::Kuro
            && small.is_some_and(|(before, size)| {
                size.eq_ignore_ascii_case("HD")
                    && !before.ends_with(['u', 'U'])
                    && folder.with_file_name(format!("{before}UHD")).is_dir()
            })
    }

    pub fn packages(self) -> Departures {
        match self {
            Self::Stock => Departures::STOCK,
            Self::Ue4 => Departures { unstated: Some(UE4), ..Departures::STOCK },
            Self::Kuro => Departures {
                unstated: Some(UE4),
                levels_flagged: true,
                offsets_from_here: true,
                longer_sections: Some("KuroRuntimeLODBias_PackedData2".into()),
                longer_skeletons: true,
                bodies_apart: Some("bUseStandaloneBodySetup".into()),
                level_distances: Some("bUseKuroLODDistance".into()),
                listed_sections: true,
                sparse_distances: true,
                frozen: Some(Frozen { textures: 176, entry: 32 }),
            },
        }
    }
}
