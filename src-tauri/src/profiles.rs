// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Game profiles, and those of the games found on this PC.

use crate::names::file_name;
use crate::system;
use prelude_launch::{Game, Steam};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// What Folio needs to open a game. The interface stores these, and passes one to [`crate::library::open`].
#[derive(Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// The folders that hold the archives, at any depth. A file in a later folder replaces the same file in an earlier one.
    pub folders: Vec<String>,
    /// The path of a key file, or empty.
    pub keyfile: String,
    /// The path of the file that says how the game's objects are laid out, or empty.
    pub mappings: String,
    /// The id of one of the [presets](crate::engine::PRESETS).
    pub engine: String,
    /// The game's executable, which must not be running while its files are read. Empty for no check.
    pub process: String,
}

impl Default for Profile {
    fn default() -> Self {
        let empty = String::new;
        Self {
            id: empty(),
            name: empty(),
            folders: Vec::new(),
            keyfile: empty(),
            mappings: empty(),
            engine: "stock".into(),
            process: empty(),
        }
    }
}

struct Known {
    id: &'static str,
    name: &'static str,
    /// Where it is installed, below a folder for games.
    at: &'static str,
    /// The game's executable, in the folder it is installed in.
    client: &'static str,
    /// The folders of its archives. The first is there in every install.
    folders: &'static [&'static str],
    /// The id of the preset that opens it.
    engine: &'static str,
}

const KNOWN: [Known; 4] = [
    Known {
        id: "wuwa",
        name: "Wuthering Waves",
        at: "Wuthering Waves/Wuthering Waves Game",
        client: "Client/Binaries/Win64/Client-Win64-Shipping.exe",
        // The game keeps its textures beside `Paks`, and downloads areas and patches to the other folder.
        folders: &["Client/Content", "Client/Saved/Resources"],
        engine: "kuro",
    },
    Known {
        id: "nte",
        name: "Neverness to Everness",
        at: "Neverness To Everness/Client/WindowsNoEditor",
        client: "HT/Binaries/Win64/HTGame.exe",
        folders: &["HT/Content/Paks"],
        engine: "stock",
    },
    Known {
        id: "silver",
        name: "Silver Palace",
        at: "SilverPalaceLauncherGlobal/Silver Palace",
        client: "SilverPalace/Binaries/Win64/SilverPalaceClient-Win64-Shipping.exe",
        folders: &["SilverPalace/Content/Paks"],
        engine: "stock",
    },
    Known {
        id: "zzz",
        name: "Zenless Zone Zero",
        at: "HoYoPlay/games/ZenlessZoneZero Game",
        client: "ZenlessZoneZero.exe",
        folders: &["ZenlessZoneZero_Data"],
        engine: "unity",
    },
];

/// Returns a profile for each known game that a launcher has installed, or that is in a folder for [games](system::games).
pub fn detected() -> Vec<Profile> {
    let (steam, places) = (Steam::system(), system::games());
    let find = |known: &Known| {
        let games = places.iter().map(|place| place.join(known.at));
        first(known, launched(known, &steam).into_iter().chain(games))
    };
    KNOWN.iter().filter_map(find).collect()
}

/// Returns the folders where the launchers say that a game is installed.
fn launched(known: &Known, steam: &Steam) -> Vec<PathBuf> {
    let Ok(game) = Game::single(known.client) else { return Vec::new() };
    let mut found = Vec::new();
    #[cfg(windows)]
    found.extend(prelude_launch::records::Records::system(&game).games.into_iter().map(|held| held.install));
    found.extend(steam.discover(&game).games().iter().map(|held| held.install().clone()));
    found.iter().map(|install| install.root().into()).collect()
}

/// Returns the profile of a game in the first of `places` that has its first folder of archives.
fn first(known: &Known, places: impl IntoIterator<Item = PathBuf>) -> Option<Profile> {
    let below = |place: &Path| known.folders.iter().map(|folder| place.join(folder)).collect::<Vec<_>>();
    let folders = places.into_iter().map(|place| below(&place)).find(|folders| folders[0].is_dir())?;
    Some(Profile {
        id: known.id.into(),
        name: known.name.into(),
        engine: known.engine.into(),
        folders: folders.iter().filter(|folder| folder.is_dir()).map(|folder| shown(folder)).collect(),
        process: file_name(known.client).into(),
        ..Default::default()
    })
}

/// Returns a path as a person writes it, with the slashes of the system and without the `\\?\` that Windows puts before one it
/// has resolved.
fn shown(path: &Path) -> String {
    let path = path.components().collect::<PathBuf>();
    let path = path.to_string_lossy();
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(&path).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_game_is_taken_from_the_first_place_that_has_its_archives() {
        let root = Path::new(env!("OUT_DIR")).join("tests/installed");
        let _ = fs::remove_dir_all(&root);
        let [gone, bare, whole, later] = ["gone", "bare", "whole", "later"].map(|name| root.join(name));
        let known = &KNOWN[0];
        fs::create_dir_all(&bare).unwrap();
        for folder in [whole.join(known.folders[0]), whole.join(known.folders[1]), later.join(known.folders[0])] {
            fs::create_dir_all(folder).unwrap();
        }
        assert!(first(known, [gone.clone(), bare.clone()]).is_none());
        let of = |place: &Path, held: &[&str]| held.iter().map(|folder| shown(&place.join(folder))).collect::<Vec<_>>();
        let made = first(known, [gone, bare, whole.clone(), later.clone()]).unwrap();
        assert_eq!((made.folders, &*made.process), (of(&whole, known.folders), "Client-Win64-Shipping.exe"));
        assert_eq!(first(known, [later.clone(), whole]).unwrap().folders, of(&later, &known.folders[..1]));
    }

    #[test]
    fn each_known_game_has_a_preset() {
        for known in &KNOWN {
            assert!(crate::engine::preset(known.engine).is_ok(), "{}", known.id);
        }
    }

    #[test]
    fn a_resolved_path_is_shown_as_a_person_writes_it() {
        for (path, wanted) in [(r"\\?\C:\Games", r"C:\Games"), (r"\\?\UNC\pc\games", r"\\pc\games"), (r"D:\a", r"D:\a")]
        {
            assert_eq!(shown(Path::new(path)), wanted);
        }
        #[cfg(windows)]
        assert_eq!(shown(Path::new(r"D:\Games/a/b")), r"D:\Games\a\b");
    }
}
