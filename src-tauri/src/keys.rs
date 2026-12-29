// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads the AES keys of a profile's key file. No error quotes the file.

use crate::input;
use anyhow::{anyhow, ensure, Context, Result};
use urtext_unreal::{Key, Keys};

/// The largest key file Folio reads.
const BYTES: u64 = 1024 * 1024;

const LINES: &str = "Invalid key file. Use one 64-digit hexadecimal key per line.";
const JSON: &str = "Invalid key file. The .json needs 64-digit hexadecimal keys in mainKey or dynamicKeys.";

/// Reads the key file at `path`: keys separated by whitespace, or the JSON that FModel reads. An empty path gives no keys.
pub fn read(path: &str) -> Result<Keys> {
    if path.is_empty() {
        return Ok(Keys::default());
    }
    let unreadable = "Cannot read the key file";
    let bytes = input::read(path, BYTES, unreadable, "The key file is larger than 1 MB.")?;
    parse(std::str::from_utf8(&bytes).context(unreadable)?)
}

fn parse(text: &str) -> Result<Keys> {
    let text = text.trim_start_matches('\u{feff}').trim();
    ensure!(!text.is_empty(), "The key file is empty.");
    let keys = if text.starts_with(['{', '[']) {
        Keys::in_text(text).map_err(|_| anyhow!(JSON))?
    } else {
        // Every word has to be a key, so that a mistyped one is noticed.
        text.split_whitespace().map(str::parse::<Key>).collect::<Result<_, _>>().map_err(|_| anyhow!(LINES))?
    };
    ensure!(!keys.is_empty(), JSON);
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(digit: char) -> String {
        format!("0x{}", digit.to_string().repeat(64))
    }

    #[test]
    fn a_json_file_gives_its_main_key_and_every_dynamic_key() {
        let (a, b, c) = (hex('A'), hex('b'), hex('3'));
        let dynamic = format!(r#"[{{"guid":"00","key":"{b}"}},{{"name":"x.pak","key":"{c}"}}]"#);
        for (text, count) in [
            (format!("\u{feff}\n{{\"mainKey\":\"{a}\",\"dynamicKeys\":{dynamic}}}"), 3),
            (format!(r#"{{"version":"1","mainKey":"{a}"}}"#), 1),
            (format!(r#"{{"mainKey":"{a}","dynamicKeys":null}}"#), 1),
            (format!(r#"{{"dynamicKeys":[{{"key":""}},{{"key":"{b}"}}]}}"#), 1),
            (format!(r#"{{"mainKey":"","dynamicKeys":{dynamic}}}"#), 2),
            (format!(r#"{{"mainKey":null,"dynamicKeys":{dynamic}}}"#), 2),
        ] {
            assert_eq!(parse(&text).unwrap().len(), count);
        }
    }

    #[test]
    fn a_text_file_gives_a_key_for_each_word() {
        assert_eq!(parse(&format!("{}\r\n{}\n", hex('a'), &hex('b')[2..])).unwrap().len(), 2);
    }

    #[test]
    fn a_file_with_no_usable_key_is_refused_without_quoting_it() {
        assert_eq!(parse(" \n").unwrap_err().to_string(), "The key file is empty.");
        for (text, message) in [
            ("secret", LINES),
            ("{}", JSON),
            ("[\"secret\"]", JSON),
            (r#"{"mainKey":"secret"}"#, JSON),
            (r#"{"dynamicKeys":"secret"}"#, JSON),
            (r#"{"mainKey":"secret"#, JSON),
            (&format!(r#"{{"mainKey":"{}","dynamicKeys":[{{"key":"{}"}}]}}"#, hex('a'), &hex('b')[..65]), JSON),
        ] {
            assert_eq!(format!("{:#}", parse(text).unwrap_err()), message, "{text}");
        }
    }
}
