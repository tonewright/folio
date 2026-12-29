// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! How the files of games differ from those that the stock engine writes.

use super::Unreal;
use std::path::Path;
use urtext_unreal::packages::Frozen;
use urtext_unreal::{Departures, PakDepartures};

/// The object version of Unreal Engine 4.26 and 4.27, for packages that do not state their own.
const UE4: i32 = 522;

/// Unreal Engine 4.26 or 4.27, where packages leave out their version.
pub const UNSTATED: Unreal =
    Unreal { packages: || Departures { unstated: Some(UE4), ..Departures::STOCK }, ..Unreal::STOCK };

/// Wuthering Waves, whose build of Unreal Engine 4 changes both the pak index and the packages.
pub const KURO: Unreal = Unreal {
    paks: PakDepartures { version: Some(12), bits_reordered: true, partly_encrypted: true, size_first: true },
    packages: || Departures {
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
    passes_over: has_larger_textures,
};

/// Whether `folder` has textures that another beside it has larger. Wuthering Waves can have them twice, in folders that
/// end with `HD` and `UHD`, and loads one of the two. Folio reads the larger ones.
fn has_larger_textures(folder: &Path) -> bool {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let small = name.len().checked_sub(2).and_then(|at| name.split_at_checked(at));
    small.is_some_and(|(before, size)| {
        size.eq_ignore_ascii_case("HD")
            && !before.ends_with(['u', 'U'])
            && folder.with_file_name(format!("{before}UHD")).is_dir()
    })
}
