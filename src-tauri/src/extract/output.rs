// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The folder that files are written to.

use anyhow::{ensure, Context, Result};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// A file that is written. It is removed unless [`Writing::finish`] is called, so a file is there whole or not at all.
pub struct Writing {
    /// Where it is written to.
    path: PathBuf,
    file: Option<File>,
    /// The file that it takes the place of once it is whole.
    replaced: Option<PathBuf>,
}

/// Creates the file at `path` below `folder`. One that is there already stays until the new one is finished.
pub fn create(folder: &Path, path: &str) -> Result<Writing> {
    static BESIDE: AtomicUsize = AtomicUsize::new(0);
    let path = folder.join(safe(path).context("Windows cannot store a file of this name.")?);
    let mut made = File::create_new(&path);
    if made.as_ref().is_err_and(|error| error.kind() == ErrorKind::NotFound) {
        fs::create_dir_all(path.parent().unwrap_or(folder))?;
        made = File::create_new(&path);
    }
    if made.is_err() && path.is_file() {
        let beside = format!("folio-{}-{}.part", std::process::id(), BESIDE.fetch_add(1, Relaxed));
        let beside = path.with_file_name(beside);
        return Ok(Writing { file: Some(File::create_new(&beside)?), path: beside, replaced: Some(path) });
    }
    Ok(Writing { path, file: Some(made?), replaced: None })
}

impl Writing {
    pub fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.file.as_mut().map_or(Ok(()), |file| file.write_all(bytes)).map_err(Into::into)
    }

    pub fn finish(mut self) -> Result<()> {
        // Windows moves no file that is open.
        self.file = None;
        if let Some(replaced) = &self.replaced {
            fs::rename(&self.path, replaced).inspect_err(|_| _ = fs::remove_file(&self.path))?;
        }
        Ok(())
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if self.file.take().is_some() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Returns a path of an archive as one below a folder. An archive states its paths itself, so this is `None` for one that
/// would leave the folder, or that Windows reads as a device or under another name.
fn safe(path: &str) -> Option<PathBuf> {
    const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
    let device = |part: &str| {
        let name = part.split('.').next().unwrap_or(part).trim_end().to_lowercase();
        let port = name.strip_prefix("com").or_else(|| name.strip_prefix("lpt"));
        let numbered =
            port.is_some_and(|n| n.chars().count() == 1 && n.contains(|n: char| "0123456789¹²³".contains(n)));
        DEVICES.contains(&&*name) || numbered
    };
    let plain = |part: &str| {
        let strange = |c: char| c < ' ' || "\\:*?\"<>|".contains(c);
        !part.is_empty() && !part.ends_with(['.', ' ']) && !part.contains(strange) && !device(part)
    };
    path.split('/').all(plain).then(|| path.split('/').collect())
}

/// Returns the free bytes of the disk that holds `folder`, or `None` if it does not say.
#[cfg(windows)]
pub fn free(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let name: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the name ends in a zero, and the other pointers may be null.
    let told = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (told != 0).then_some(free)
}

#[cfg(not(windows))]
pub fn free(_: &Path) -> Option<u64> {
    None
}

/// Shows `folder` in Explorer.
pub fn show(folder: &Path) -> Result<()> {
    ensure!(folder.is_dir(), "This folder is no longer there.");
    let mut explorer = Command::new("explorer.exe");
    // Explorer reads a comma as the end of a path unless the path is in quotes, which no path holds itself.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(&mut explorer, format!("\"{}\"", folder.display()));
    explorer.spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_below_the_folder_it_is_written_in() {
        assert_eq!(safe("Game/Content/a.uasset"), Some(["Game", "Content", "a.uasset"].iter().collect()));
        for path in ["Game/.a", "com/console", "a/null.b", "a/com10"] {
            assert!(safe(path).is_some(), "{path}");
        }
        for path in [
            "../a",
            "Game/../../a",
            "/etc/a",
            "C:/a",
            "Game/a:b",
            "Game\\..\\a",
            "Game//a",
            "./a",
            "",
            "a/NUL",
            "aux/a",
            "a/Com1.uasset",
            "a/con .txt",
            "a/b.",
            "a/b ",
            "a/b\n",
            "a/b?",
        ] {
            assert_eq!(safe(path), None, "{path}");
        }
    }

    #[test]
    fn a_file_replaces_another_once_it_is_whole_and_otherwise_leaves_nothing() {
        let folder = PathBuf::from(env!("OUT_DIR")).join("tests/output");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let held = || {
            let files = fs::read_dir(folder.join("deep")).unwrap().map(|file| file.unwrap().path());
            files.map(|path| fs::read_to_string(path).unwrap()).collect::<Vec<_>>()
        };
        for (text, finished, left) in [
            ("none", false, vec![]),
            ("first", true, vec!["first"]),
            ("second", true, vec!["second"]),
            ("third", false, vec!["second"]),
        ] {
            let mut file = create(&folder, "deep/file.txt").unwrap();
            file.write(text.as_bytes()).unwrap();
            if finished {
                file.finish().unwrap();
            } else {
                drop(file);
            }
            assert_eq!(held(), left);
        }
    }
}
