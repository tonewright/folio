// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Shows places on the disk in Explorer.

use crate::fault::Fault;
use anyhow::{ensure, Result};
use std::path::Path;
use std::process::Command;

/// Shows the folder at `path`, or the file there marked in its folder.
pub fn show(path: &Path) -> Result<()> {
    ensure!(path.exists(), Fault::FolderGone);
    let mut explorer = Command::new("explorer.exe");
    // Explorer reads a comma as the end of a path unless the path is in quotes, which no path holds itself.
    #[cfg(windows)]
    {
        let mark = if path.is_file() { "/select," } else { "" };
        std::os::windows::process::CommandExt::raw_arg(&mut explorer, format!("{mark}\"{}\"", path.display()));
    }
    explorer.spawn()?;
    Ok(())
}
