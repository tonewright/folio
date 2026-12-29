// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Has Windows open `.folioplugin` files with this Folio, for this person alone. Folio has no installer that would. On Linux
//! a plugin is added in the settings.

use anyhow::Result;

/// Whether a double-click on a plugin opens the program that runs now, or `None` where Folio cannot change that.
pub fn is_ours() -> Option<bool> {
    cfg!(windows).then(|| registry::is_ours(CLASSES).unwrap_or_default())
}

/// Has a double-click on a plugin open this program, or nothing again.
pub fn set_ours(ours: bool) -> Result<()> {
    registry::set_ours(CLASSES, ours)
}

const CLASSES: &str = r"Software\Classes";

#[cfg(windows)]
mod registry {
    use crate::fault::Fault;
    use anyhow::{ensure, Result};
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegDeleteTreeW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    /// What the registry calls these files.
    const NAME: &str = "Folio.Plugin";

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    /// Returns the text that a key has, or `None` for another or none.
    fn text_of(key: &str) -> Option<String> {
        let (key, mut text, mut size) = (wide(key), vec![0u16; 2048], 4096);
        let (held, none) = (text.as_mut_ptr().cast(), null_mut());
        let answer =
            unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), null_mut(), RRF_RT_REG_SZ, none, held, &mut size) };
        // The size counts the zero at the end.
        let length = (size as usize / 2).saturating_sub(1);
        (answer == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..length.min(text.len())]))
    }

    fn set(key: &str, text: &str) -> Result<()> {
        let (key, text) = (wide(key), wide(text));
        let size = size_of_val(&*text) as u32;
        let answer =
            unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), null_mut(), REG_SZ, text.as_ptr().cast(), size) };
        ensure!(answer == ERROR_SUCCESS, Fault::PluginsOpening);
        Ok(())
    }

    fn remove(key: &str) -> Result<()> {
        let key = wide(key);
        let answer = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) };
        ensure!([ERROR_SUCCESS, ERROR_FILE_NOT_FOUND].contains(&answer), Fault::PluginsOpening);
        Ok(())
    }

    fn keys(classes: &str) -> [String; 3] {
        let name = format!(r"{classes}\{NAME}");
        [format!(r"{classes}\.folioplugin"), format!(r"{name}\shell\open\command"), name]
    }

    fn command() -> Result<String> {
        Ok(format!("\"{}\" \"%1\"", std::env::current_exe()?.display()))
    }

    pub fn is_ours(classes: &str) -> Result<bool> {
        let [extension, open, _] = keys(classes);
        Ok(text_of(&extension).as_deref() == Some(NAME) && text_of(&open) == Some(command()?))
    }

    pub fn set_ours(classes: &str, ours: bool) -> Result<()> {
        let [extension, open, name] = keys(classes);
        if ours {
            set(&open, &command()?)?;
            return set(&extension, NAME);
        }
        // Another program may have taken the files over since.
        if text_of(&extension).as_deref() == Some(NAME) {
            remove(&extension)?;
        }
        remove(&name)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn windows_opens_plugins_with_folio_until_it_is_told_not_to() {
            let classes = r"Software\FolioTests\Classes";
            remove(classes).unwrap();
            assert!(!is_ours(classes).unwrap());
            set_ours(classes, true).unwrap();
            assert!(is_ours(classes).unwrap());
            set(&keys(classes)[0], "Another.Program").unwrap();
            assert!(!is_ours(classes).unwrap());
            set_ours(classes, false).unwrap();
            assert_eq!(text_of(&keys(classes)[0]).as_deref(), Some("Another.Program"));
            assert_eq!(text_of(&keys(classes)[1]), None);
            remove(r"Software\FolioTests").unwrap();
        }
    }
}

#[cfg(not(windows))]
mod registry {
    pub fn is_ours(_: &str) -> anyhow::Result<bool> {
        Ok(false)
    }

    pub fn set_ours(_: &str, _: bool) -> anyhow::Result<()> {
        anyhow::bail!(crate::fault::Fault::PluginsOpening)
    }
}
