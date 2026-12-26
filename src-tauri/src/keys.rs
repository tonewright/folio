// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads the AES keys of a profile's key file. No error quotes the file.

use crate::input;
use anyhow::{anyhow, ensure, Context, Result};
use serde::Deserialize;
use urtext_unreal::{Key, Keys};

/// The largest key file Folio reads.
const BYTES: u64 = 1024 * 1024;

const LINES: &str = "Invalid key file. Use one 64-digit hexadecimal key per line.";
const JSON: &str = "Invalid key file. The .json needs 64-digit hexadecimal keys in mainKey or dynamicKeys.";

/// The JSON that FModel's AES endpoints serve. An archive tries every key in turn, so the GUIDs beside them are not read.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Endpoint {
    main_key: Option<String>,
    dynamic_keys: Option<Vec<Dynamic>>,
}

#[derive(Deserialize)]
struct Dynamic {
    key: String,
}

/// Reads the key file at `path`: JSON as [`Endpoint`] describes, or keys separated by whitespace. An empty path gives no
/// keys.
pub fn read(path: &str) -> Result<Keys> {
    if path.is_empty() {
        return Ok(Keys::default());
    }
    let unreadable = "Cannot read the selected key file";
    let bytes = input::read(path, BYTES, unreadable, "Key file exceeds 1 MiB.")?;
    parse(std::str::from_utf8(&bytes).context(unreadable)?)
}

fn parse(text: &str) -> Result<Keys> {
    let text = text.trim_start_matches('\u{feff}').trim();
    ensure!(!text.is_empty(), "The key file is empty.");
    if !text.starts_with(['{', '[']) {
        return collect(text.split_whitespace(), LINES);
    }
    // serde_json's own error can quote the file, so it is dropped.
    let file: Endpoint = serde_json::from_str(text).map_err(|_| anyhow!(JSON))?;
    let dynamic = file.dynamic_keys.iter().flatten().map(|dynamic| dynamic.key.as_str());
    let all = file.main_key.as_deref().into_iter().chain(dynamic);
    collect(all.filter(|key| !key.is_empty()), JSON)
}

fn collect<'a>(spelled: impl Iterator<Item = &'a str>, invalid: &'static str) -> Result<Keys> {
    let keys: Keys = spelled.map(|key| key.parse::<Key>().map_err(|_| anyhow!(invalid))).collect::<Result<_>>()?;
    ensure!(!keys.is_empty(), invalid);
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
        ] {
            assert_eq!(format!("{:#}", parse(text).unwrap_err()), message, "{text}");
        }
    }
}
