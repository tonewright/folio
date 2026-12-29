// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use anyhow::Result;
use std::os::windows::{ffi::OsStrExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

/// Marks a file in its folder.
pub fn show(path: &Path) -> Result<()> {
    let mark = if path.is_file() { "/select," } else { "" };
    // Explorer reads a comma as the end of a path unless the path is in quotes, which no path holds itself.
    Command::new("explorer.exe").raw_arg(format!("{mark}\"{}\"", path.display())).spawn()?;
    Ok(())
}

pub fn free(folder: &Path) -> Option<u64> {
    let name: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the name ends in a zero, and the other pointers may be null.
    let told = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (told != 0).then_some(free)
}

/// `Games` at the top of each drive.
pub fn games() -> Vec<PathBuf> {
    ('C'..='Z').map(|drive| format!(r"{drive}:\Games").into()).collect()
}
