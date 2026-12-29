// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What a plugin can read of a file. The names are those of `Read` in src-tauri/src/plugins/manifest.rs, and what each returns
// is described in plugins/folio.d.ts. A change of either is a change for every plugin.

import { readBuffers, readBytes, readGeometry, readLevel, readMaterial, readPicture, readProperties, readUses } from "../backend/backend";

/** What one call of `bytes` gives, and what Rust gives at a time. */
const MOST = 64 << 20;
const PAGE = 1 << 20;

/** Returns `number`, which a plugin gave, if it can count something. */
function whole(number) {
  if (!Number.isSafeInteger(number) || number < 0) throw new Error("A place, length or level must be a whole number");
  return number;
}

async function bytesOf(file, part, offset, length = MOST) {
  if (whole(length) > MOST) throw new Error("Ask for at most 64 MB at a time");
  const pages = [];
  let size = 0;
  whole(offset);
  while (size < length) {
    const page = await readBytes(file, part, offset + size, Math.min(PAGE, length - size));
    pages.push(page);
    size += page.length;
    if (page.length < PAGE) break;
  }
  const bytes = new Uint8Array(size);
  let at = 0;
  for (const page of pages) {
    bytes.set(page, at);
    at += page.length;
  }
  return bytes;
}

export const READS = {
  async pixels(file, level) {
    const { width, height, full, format, bytes } = await readPicture(file, level === null ? null : whole(level));
    return { width, height, full, format, rgba: new Uint8ClampedArray(bytes) };
  },
  level: (file, level) => readLevel(file, whole(level)),
  geometry: readGeometry,
  buffers: readBuffers,
  bytes: bytesOf,
  material: readMaterial,
  properties: readProperties,
  uses: readUses,
};
