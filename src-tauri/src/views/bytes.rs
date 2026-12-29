// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A file's bytes, a range at a time.

use super::{stored, Viewer};
use crate::engine::Bytes;
use crate::library::File;
use anyhow::{ensure, Context, Result};

/// The most bytes given by one call.
const MOST: u64 = 1 << 20;

impl Viewer {
    /// Returns the bytes from `offset`, at most `length` of them. `part` is the name of one of the file's
    /// [parts](super::Part), or empty for the file itself.
    pub fn bytes(&self, file: &File, part: &str, offset: u64, length: u64) -> Result<Vec<u8>> {
        self.member(file, part, |member| {
            let mut bytes = Vec::new();
            let length = length.min(MOST).min(member.len().saturating_sub(offset));
            if length > 0 {
                member.range(offset, length as usize, &mut bytes)?;
            }
            Ok(bytes)
        })
    }

    /// Returns where `wanted` is first found from `offset` on, and its length in bytes. `wanted` is text, which is found in
    /// either case, or bytes as hexadecimal digits after `0x`.
    pub fn find(&self, file: &File, part: &str, wanted: &str, offset: u64) -> Result<Option<(u64, usize)>> {
        let digits = wanted.strip_prefix("0x");
        let needles = needles(wanted, digits)?;
        let longest = needles.iter().map(Vec::len).max().unwrap_or(0) as u64;
        self.member(file, part, |member| {
            let (mut at, mut bytes) = (offset, Vec::new());
            while at < member.len() {
                member.range(at, (member.len() - at).min(MOST) as usize, &mut bytes)?;
                if digits.is_none() {
                    bytes.make_ascii_lowercase();
                }
                let found = needles.iter().filter_map(|needle| Some((position(&bytes, needle)?, needle.len())));
                if let Some((within, length)) = found.min() {
                    return Ok(Some((at + within as u64, length)));
                }
                // The next range overlaps this one, so that a match across the two is found.
                at += if (bytes.len() as u64) < MOST { MOST } else { MOST + 1 - longest };
            }
            Ok(None)
        })
    }

    fn member<T>(&self, file: &File, part: &str, read: impl FnOnce(&mut dyn Bytes) -> Result<T>) -> Result<T> {
        let mut stored = stored(self.library.naming(), &file.path).into_iter();
        let wanted = stored.find(|(name, _)| part.is_empty() || name == part);
        let (_, path) = wanted.context("This file has no such part.")?;
        self.library.bytes_at(file, &path, read)
    }
}

/// Returns the bytes that `digits` spell, or those that `wanted` may stand for in lower case, as text can be stored as UTF-8
/// or as UTF-16.
fn needles(wanted: &str, digits: Option<&str>) -> Result<Vec<Vec<u8>>> {
    let needles = match digits {
        Some(digits) => {
            let digits: Vec<_> = digits.chars().filter(|c| !c.is_whitespace()).map(|c| c.to_digit(16)).collect();
            let digits: Option<Vec<_>> = digits.into_iter().collect();
            let digits = digits.filter(|digits| digits.len() % 2 == 0).context("Use two hexadecimal digits a byte.")?;
            vec![digits.as_chunks().0.iter().map(|[high, low]| (high * 16 + low) as u8).collect::<Vec<_>>()]
        }
        None => {
            let lower = wanted.to_ascii_lowercase();
            vec![lower.as_bytes().to_vec(), lower.encode_utf16().flat_map(u16::to_le_bytes).collect()]
        }
    };
    ensure!(needles.iter().all(|needle| !needle.is_empty() && needle.len() <= 1024), "Type what to find.");
    Ok(needles)
}

fn position(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    let (&first, rest) = needle.split_first()?;
    let mut at = 0;
    loop {
        at += bytes.get(at..)?.iter().position(|&byte| byte == first)?;
        if bytes[at + 1..].starts_with(rest) {
            return Some(at);
        }
        at += 1;
    }
}
