// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Checks that a game is not running while its files are read.

use anyhow::{anyhow, bail, Result};
use prelude_launch::{Activity, Snapshot};

/// Fails if a process with the image name `process` runs, with or without its `.exe`, or if that cannot be told. An empty
/// name passes.
pub fn ensure_closed(process: &str) -> Result<()> {
    let name = process.trim().to_lowercase();
    match name.strip_suffix(".exe").unwrap_or(&name) {
        "" => Ok(()),
        name => ensure_absent(name, &Snapshot::capture()),
    }
}

fn ensure_absent(name: &str, running: &Snapshot) -> Result<()> {
    match running.activity_for_names(&[name, &format!("{name}.exe")]) {
        Activity::Idle => Ok(()),
        Activity::Running => bail!("Quit the game before opening its files."),
        _ => {
            let why = running.problem().map(ToString::to_string).unwrap_or_default();
            Err(anyhow!(why).context("Could not check whether the game is running."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_process_is_found_with_or_without_its_extension() {
        let running = std::env::current_exe().unwrap();
        for name in [running.file_name().unwrap(), running.file_stem().unwrap()] {
            assert!(ensure_closed(&name.to_str().unwrap().to_uppercase()).is_err(), "{name:?}");
        }
        assert!(ensure_closed("folio-is-not-running.exe").is_ok());
    }

    #[test]
    fn a_game_counts_as_running_where_that_cannot_be_told() {
        let unknown = Snapshot::failed(std::io::Error::other("no list"));
        let error = ensure_absent("game", &unknown).unwrap_err();
        assert_eq!(format!("{error:#}"), "Could not check whether the game is running.: no list");
    }
}
