// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The form in which a file reaches the interface: the length of a JSON header as a little-endian `u32`, the header, then
//! the bytes it describes. `src/backend/packet.js` reads it.

use anyhow::Result;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// What the interface shows beside a file's picture.
#[derive(Default, Serialize)]
pub struct Header {
    /// What the file is: `Texture`, `Static mesh`, `File`. A thumbnail of anything but a texture has its class instead.
    pub kind: String,
    /// The size of the picture that follows, in pixels.
    #[serde(flatten)]
    pub picture: Option<Picture>,
    /// The size of the whole file in bytes, where only its start follows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Facts by their label.
    pub info: BTreeMap<&'static str, Value>,
    /// The package's objects, each with its class.
    pub objects: Vec<String>,
    pub links: Vec<Link>,
}

#[derive(Serialize)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
}

/// A reference to another package.
#[derive(Serialize)]
pub struct Link {
    pub label: String,
    pub name: String,
    /// Where the package is mounted, if it is.
    pub path: Option<String>,
}

impl Header {
    pub fn new(kind: impl Into<String>) -> Self {
        Self { kind: kind.into(), ..Self::default() }
    }

    /// Writes the packet of this header and `body`.
    pub fn packet(&self, body: &[u8]) -> Result<Vec<u8>> {
        let header = serde_json::to_vec(self)?;
        let mut packet = Vec::with_capacity(4 + header.len() + body.len());
        packet.extend_from_slice(&(header.len() as u32).to_le_bytes());
        packet.extend_from_slice(&header);
        packet.extend_from_slice(body);
        Ok(packet)
    }
}

/// Splits a packet into its header and its body.
#[cfg(test)]
pub fn unpack(packet: &[u8]) -> (Value, &[u8]) {
    let (length, rest) = packet.split_first_chunk().unwrap();
    let (header, body) = rest.split_at(u32::from_le_bytes(*length) as usize);
    (serde_json::from_slice(header).unwrap(), body)
}
