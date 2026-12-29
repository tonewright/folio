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

/** Returns a function that gives the next `size` of `bytes` each time, as a copy. */
export function cutter(bytes) {
  let at = 0;
  return (size) => bytes.slice(at, (at += size));
}

/** Reads packets that follow each other, each after its own length. One that could not be made is null. */
export function readPackets(packets) {
  const items = [];
  for (let at = 0; at < packets.length; ) {
    const start = at + 4;
    at = start + readLength(packets, at);
    items.push(at > start ? readPacket(packets.subarray(start, at)) : null);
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

/** Reads JSON. A whole number too large for JavaScript, as the id of an object can be, becomes a text of the same digits. */
export const readJson = (bytes) =>
  JSON.parse(new TextDecoder().decode(bytes), (_, value, { source }) =>
    typeof value === "number" && !Number.isSafeInteger(value) && /^-?\d+$/.test(source) ? source : value,
  );
