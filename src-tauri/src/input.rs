// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads the files a person chooses.

use anyhow::{ensure, Context, Result};
use std::fs::File;
use std::io::Read;

/// Reads the file at `path`, of at most `limit` bytes. `unreadable` and `oversized` are the errors a person sees.
pub fn read(path: &str, limit: u64, unreadable: &'static str, oversized: &'static str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path).and_then(|file| file.take(limit + 1).read_to_end(&mut bytes)).context(unreadable)?;
    ensure!(bytes.len() as u64 <= limit, oversized);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_up_to_its_limit() {
        let path = concat!(env!("OUT_DIR"), "/input.txt");
        std::fs::write(path, "12345").unwrap();
        assert_eq!(read(path, 5, "unreadable", "oversized").unwrap(), b"12345");
        assert_eq!(read(path, 4, "unreadable", "oversized").unwrap_err().to_string(), "oversized");
        let missing = read(&format!("{path}.missing"), 5, "unreadable", "oversized");
        assert_eq!(missing.unwrap_err().to_string(), "unreadable");
    }
}
