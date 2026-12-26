// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Reads what src-tauri/src/packet.rs writes.

/**
 * Reads a packet: the length of a JSON header as a little-endian u32, the header, then the bytes it describes.
 * Returns the header with those as `bytes`, a view of the packet.
 */
export function readPacket(packet) {
  const start = 4 + readLength(packet, 0);
  const header = JSON.parse(new TextDecoder().decode(packet.subarray(4, start)));
  return { ...header, bytes: packet.subarray(start) };
}

/**
 * Reads one packet for each path, each after its own length. Returns an object by path, with null for a package that
 * could not be read.
 */
export function readPackets(packets, paths) {
  const items = {};
  let at = 0;
  for (const path of paths) {
    const start = at + 4;
    at = start + readLength(packets, at);
    items[path] = at > start ? readPacket(packets.subarray(start, at)) : null;
  }
  return items;
}

const readLength = (bytes, at) => new DataView(bytes.buffer, bytes.byteOffset).getUint32(at, true);

/**
 * Returns a copy of RGBA `bytes` to draw: the colours as they are for "RGB", or one of "R", "G", "B" and "A" as grey.
 * The copy is opaque, as games often keep data other than opacity in a texture's alpha.
 */
export function channelPixels(bytes, channel = "RGB") {
  const pixels = new Uint8ClampedArray(bytes);
  const index = channel === "RGB" ? -1 : "RGBA".indexOf(channel);
  for (let i = 0; i < pixels.length; i += 4) {
    if (index >= 0) pixels[i] = pixels[i + 1] = pixels[i + 2] = pixels[i + index];
    pixels[i + 3] = 255;
  }
  return pixels;
}
