// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The form in which bytes reach the interface: the length of a JSON header as a little-endian `u32`, the header, then the
//! bytes it describes. `src/backend/packet.js` reads it.

use anyhow::Result;
use serde::Serialize;

pub fn packet(header: &impl Serialize, body: &[u8]) -> Result<Vec<u8>> {
    let header = serde_json::to_vec(header)?;
    let mut packet = Vec::with_capacity(4 + header.len() + body.len());
    packet.extend_from_slice(&(header.len() as u32).to_le_bytes());
    packet.extend_from_slice(&header);
    packet.extend_from_slice(body);
    Ok(packet)
}

/// Joins packets, each after its own length. A length of 0 stands for a packet that could not be made.
pub fn joined(packets: impl Iterator<Item = Result<Vec<u8>>>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for packet in packets {
        let packet = packet.unwrap_or_default();
        bytes.extend_from_slice(&(packet.len() as u32).to_le_bytes());
        bytes.extend(packet);
    }
    bytes
}

/// Splits a packet into its header and its body.
#[cfg(test)]
pub fn unpack(packet: &[u8]) -> (serde_json::Value, &[u8]) {
    let (length, rest) = packet.split_first_chunk().unwrap();
    let (header, body) = rest.split_at(u32::from_le_bytes(*length) as usize);
    (serde_json::from_slice(header).unwrap(), body)
}
