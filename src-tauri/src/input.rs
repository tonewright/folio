// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads the files a person chooses.

use crate::fault::Fault;
use anyhow::{ensure, Context, Result};
use std::fs::File;
use std::io::Read;

/// Reads the file at `path`, of at most `limit` bytes. `unread` and `large` are the faults if it cannot be.
pub fn read(path: &str, limit: u64, unread: Fault, large: Fault) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path).and_then(|file| file.take(limit + 1).read_to_end(&mut bytes)).context(unread)?;
    ensure!(bytes.len() as u64 <= limit, large);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_up_to_its_limit() {
        let path = concat!(env!("OUT_DIR"), "/input.txt");
        std::fs::write(path, "12345").unwrap();
        let fault = |path: &str, limit| {
            let error = read(path, limit, Fault::KeysUnread, Fault::KeysLarge).err()?;
            error.downcast_ref().copied()
        };
        let missing = format!("{path}.missing");
        assert_eq!(
            [fault(path, 5), fault(path, 4), fault(&missing, 5)],
            [None, Some(Fault::KeysLarge), Some(Fault::KeysUnread)]
        );
    }
}
