// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What Folio asks of the system that it runs on. Windows and Linux answer each in a file of their own.

use crate::fault::Fault;
use anyhow::{ensure, Result};
use std::path::{Path, PathBuf};

#[cfg(not(windows))]
#[path = "system/linux.rs"]
mod own;
#[cfg(windows)]
#[path = "system/windows.rs"]
mod own;

/// Shows the folder at `path` in the file manager, or that of the file there.
pub fn show(path: &Path) -> Result<()> {
    ensure!(path.exists(), Fault::FolderGone);
    own::show(path)
}

/// Returns the free bytes of the disk that holds `folder`, or `None` if it does not say.
pub fn free(folder: &Path) -> Option<u64> {
    own::free(folder)
}

/// Returns the folders where a person may keep games without a launcher that says so. They need not be there.
pub fn games() -> Vec<PathBuf> {
    own::games()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disk_says_how_much_is_free() {
        assert!(free(Path::new(env!("OUT_DIR"))).is_some_and(|free| free > 0));
        assert_eq!(free(Path::new("no such folder")), None);
    }
}
