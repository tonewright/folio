// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A file that is no package, as text or as a picture.

use crate::kind::{image_type, Kind};
use crate::library::{File, Library};
use crate::packet::packet;
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::{Game, OnDisk};

/// The largest file shown as text or as a picture. A longer one still shows as bytes.
const WHOLE: u64 = 32 << 20;
/// How much of a file is read to tell whether it is text.
const START: u64 = 4096;

/// The header of a text. The text follows as UTF-8.
#[derive(Serialize)]
struct Text {
    /// How the file spells it.
    encoding: &'static str,
}

/// The header of a picture that a browser can show. The file follows.
#[derive(Serialize)]
struct Image {
    media: &'static str,
}

impl Library {
    /// Returns the packet of a [`Text`].
    pub fn text(&self, file: &File) -> Result<Vec<u8>> {
        let (encoding, text) = decode(&whole(&*self.source(file)?, &file.path)?);
        packet(&Text { encoding }, text.as_bytes())
    }

    /// Returns the packet of an [`Image`].
    pub fn image(&self, file: &File) -> Result<Vec<u8>> {
        let media = image_type(&file.path).context("This file is not a picture.")?;
        packet(&Image { media }, &whole(&*self.source(file)?, &file.path)?)
    }
}

fn whole(game: &Game<OnDisk>, path: &str) -> Result<Vec<u8>> {
    let mut reader = Reader::default();
    let mut member = game.files().member(path, &mut reader)?.context("This file is not mounted.")?;
    ensure!(member.len() <= WHOLE, "This file is too large to show whole.");
    let mut bytes = Vec::new();
    member.range(0, member.len() as usize, &mut bytes)?;
    Ok(bytes)
}

/// Returns the kind of a file that its content bears out. `named` is the kind its path suggests.
pub fn kind(game: &Game<OnDisk>, path: &str, named: Kind) -> Result<Kind> {
    let mut reader = Reader::default();
    let mut member = game.files().member(path, &mut reader)?.context("This file is not mounted.")?;
    let size = member.len();
    if size > WHOLE {
        return Ok(Kind::Other);
    }
    if named == Kind::Image {
        return Ok(named);
    }
    let mut start = Vec::new();
    member.range(0, size.min(START) as usize, &mut start)?;
    Ok(if is_text(&start) { Kind::Text } else { Kind::Other })
}

/// Whether bytes from the start of a file are text. The last character may be cut.
fn is_text(start: &[u8]) -> bool {
    if wide(start).is_some() {
        return true;
    }
    let text = match std::str::from_utf8(start) {
        Ok(text) => text,
        Err(error) if error.error_len().is_none() => {
            std::str::from_utf8(&start[..error.valid_up_to()]).unwrap_or_default()
        }
        Err(_) => return false,
    };
    !text.chars().any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r' | '\u{c}'))
}

/// The name of an encoding, and how it joins two bytes to a unit.
type Wide = (&'static str, fn([u8; 2]) -> u16);

/// Returns the encoding of a UTF-16 file, by its byte order mark.
fn wide(bytes: &[u8]) -> Option<Wide> {
    match bytes {
        [0xff, 0xfe, ..] => Some(("UTF-16 LE", u16::from_le_bytes)),
        [0xfe, 0xff, ..] => Some(("UTF-16 BE", u16::from_be_bytes)),
        _ => None,
    }
}

fn decode(bytes: &[u8]) -> (&'static str, String) {
    if let Some((encoding, unit)) = wide(bytes) {
        let units: Vec<_> = bytes[2..].as_chunks().0.iter().map(|&pair| unit(pair)).collect();
        return (encoding, String::from_utf16_lossy(&units));
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    ("UTF-8", String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_told_from_other_bytes_and_read_in_its_encoding() {
        for (bytes, text) in [
            (&b"[Core]\r\n\tA=1"[..], Some(("UTF-8", "[Core]\r\n\tA=1"))),
            (b"\xef\xbb\xbf\xc3\x89", Some(("UTF-8", "É"))),
            (b"\xff\xfe\xc9\0A\0", Some(("UTF-16 LE", "ÉA"))),
            (b"\xfe\xff\0\xc9", Some(("UTF-16 BE", "É"))),
            (b"", Some(("UTF-8", ""))),
            (b"\x04\0\0\0", None),
            (b"caf\xe9 au lait", None),
        ] {
            let read = is_text(bytes).then(|| decode(bytes));
            assert_eq!(read.as_ref().map(|(encoding, text)| (*encoding, text.as_str())), text, "{bytes:?}");
        }
        assert!(is_text("a cut É".as_bytes().split_last().unwrap().1));
    }
}
