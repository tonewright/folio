// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Keeps Folio away from a game that is running.

use anyhow::Result;

/// Fails if a process named `process` is running. An empty name is never checked, and `.exe` can be left out.
///
/// Only Windows is checked.
pub fn ensure_closed(process: &str) -> Result<()> {
    let process = process.trim();
    if process.is_empty() {
        return Ok(());
    }
    #[cfg(windows)]
    {
        use anyhow::{bail, ensure};
        use std::os::windows::process::CommandExt;
        use std::path::Path;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut image = process.to_owned();
        if !image.to_ascii_lowercase().ends_with(".exe") {
            image.push_str(".exe");
        }
        let output = Command::new(Path::new(&std::env::var("SystemRoot")?).join("System32/tasklist.exe"))
            .args(["/NH", "/FO", "CSV", "/FI", &format!("IMAGENAME eq {image}")])
            .creation_flags(CREATE_NO_WINDOW)
            .output()?;
        ensure!(output.status.success(), "Could not check whether the game is running.");
        // Each line starts with the quoted image name. A filter that matches nothing prints a sentence instead.
        if String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|line| line.split('"').nth(1).is_some_and(|name| name.eq_ignore_ascii_case(&image)))
        {
            bail!("Quit the game before opening its files.")
        }
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_running_process_is_found_with_or_without_its_extension() {
        let running = std::env::current_exe().unwrap();
        for name in [running.file_name().unwrap(), running.file_stem().unwrap()] {
            assert!(ensure_closed(name.to_str().unwrap()).is_err(), "{name:?}");
        }
        assert!(ensure_closed("folio-is-not-running.exe").is_ok());
    }
}
