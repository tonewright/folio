// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The engine presets a profile can choose.

use serde::{Deserialize, Serialize};
use urtext_unreal::{assets::Frozen, Departures, PakDepartures};

/// The object version of Unreal Engine 4.26 and 4.27, for packages that do not state their own.
const UE4: i32 = 522;

/// How a game's files differ from the stock engine's. The interface names each in
/// `src/settings/settings.jsx`.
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
                frozen: Some(Frozen { textures: 176, entry: 32 }),
                ..Departures::STOCK
            },
        }
    }
}
