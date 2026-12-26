// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Checks that a game is not running while its files are read.

use anyhow::Result;

/// Fails if a process with the image name `process` runs, with or without its `.exe`. An empty name passes.
#[cfg(windows)]
pub fn ensure_closed(process: &str) -> Result<()> {
    use anyhow::{bail, Context};

    let wanted = image(process.trim());
    if wanted.is_empty() {
        return Ok(());
    }
    if running().context("Could not check whether the game is running.")?.any(|name| image(&name) == wanted) {
        bail!("Quit the game before opening its files.")
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn ensure_closed(_: &str) -> Result<()> {
    Ok(())
}

#[cfg(windows)]
fn image(name: &str) -> String {
    let name = name.to_lowercase();
    name.strip_suffix(".exe").map(str::to_owned).unwrap_or(name)
}

/// Returns the image name of every process. Folio asks before each read, and starting `tasklist` would take far longer.
#[cfg(windows)]
fn running() -> std::io::Result<impl Iterator<Item = String>> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };

    // SAFETY: the call takes no pointer.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the handle is valid and nothing else owns it.
    let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
    let mut first = true;
    Ok(std::iter::from_fn(move || {
        let size = size_of::<PROCESSENTRY32W>() as u32;
        let mut entry = PROCESSENTRY32W { dwSize: size, ..Default::default() };
        let next = if std::mem::take(&mut first) { Process32FirstW } else { Process32NextW };
        // SAFETY: the snapshot is open, and the entry states its own size.
        let found = unsafe { next(snapshot.as_raw_handle(), &mut entry) } != 0;
        found.then(|| {
            let end = entry.szExeFile.iter().position(|&unit| unit == 0).unwrap_or(entry.szExeFile.len());
            String::from_utf16_lossy(&entry.szExeFile[..end])
        })
    }))
}

#[cfg(all(test, windows))]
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
}
