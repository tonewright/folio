// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! What the JSON of an asset is made of, alike for every engine.

use serde::{Serialize, Serializer};

/// What cannot be read: an object with the one key `$unread`, which says why.
pub struct Unread<'a>(pub &'a str);

impl Serialize for Unread<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map([("$unread", self.0)])
    }
}

/// Bytes, as a text of two hexadecimal digits each.
pub struct Hex<'a>(pub &'a [u8]);

impl Serialize for Hex<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&self.0.iter().map(|byte| format!("{byte:02x}")).collect::<String>())
    }
}
