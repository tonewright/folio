// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use anyhow::Result;
use std::ffi::CString;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, thread};

pub fn show(path: &Path) -> Result<()> {
    // No file manager is sure to mark a file.
    let folder = if path.is_file() { path.parent().unwrap_or(path) } else { path };
    let mut opened = Command::new("xdg-open").arg(folder).spawn()?;
    // One that nobody waits for stays in the list of processes for as long as Folio runs.
    thread::spawn(move || opened.wait());
    Ok(())
}

pub fn free(folder: &Path) -> Option<u64> {
    let name = CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut disk = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: the name ends in a zero, and the answer is only read if there is one.
    let disk = unsafe { (libc::statvfs(name.as_ptr(), disk.as_mut_ptr()) == 0).then(|| disk.assume_init()) }?;
    Some(disk.f_bavail * disk.f_frsize)
}

/// `Games` in the home folder and at the top of each disk that is mounted for people.
pub fn games() -> Vec<PathBuf> {
    let user = env::var("USER").unwrap_or_default();
    let places = ["/mnt".into(), format!("/media/{user}"), format!("/run/media/{user}")];
    let disks = places.iter().filter_map(|place| fs::read_dir(place).ok()).flatten().flatten().map(|disk| disk.path());
    env::home_dir().into_iter().chain(disks).map(|place| place.join("Games")).collect()
}
