// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Packs a plugin's folder as a file that Folio can add: `node plugins/pack.mjs plugins/hashes`. A `.folioplugin` file is a zip
// archive, so any program that writes those does as well.

import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { crc32, deflateRawSync } from "node:zlib";

const [LOCAL, CENTRAL, END] = [0x04034b50, 0x02014b50, 0x06054b50];
/** 1 January 1980. Without the present time, the same files always make the same archive. */
const DATE = 0x21;

const u16 = (...numbers) => Buffer.from(Uint16Array.from(numbers).buffer);
const u32 = (...numbers) => Buffer.from(Uint32Array.from(numbers).buffer);

/** Returns a zip archive of `files`, each a name and its bytes. */
export function packed(files) {
  const [parts, entries] = [[], []];
  let at = 0;
  for (const [name, bytes] of files) {
    const [path, held] = [Buffer.from(name), deflateRawSync(bytes)];
    const about = Buffer.concat([u16(20, 0, 8, 0, DATE), u32(crc32(bytes), held.length, bytes.length), u16(path.length, 0)]);
    parts.push(u32(LOCAL), about, path, held);
    entries.push(u32(CENTRAL), u16(20), about, u16(0, 0, 0), u32(0, at), path);
    at += 4 + about.length + path.length + held.length;
  }
  const list = Buffer.concat(entries);
  return Buffer.concat([...parts, list, u32(END), u16(0, 0, files.length, files.length), u32(list.length, at), u16(0)]);
}

/** Returns the files of a folder and of those in it, but for hidden ones. */
export function filesOf(folder) {
  const entries = readdirSync(folder, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile());
  const names = entries.map((entry) => join(entry.parentPath, entry.name).slice(resolve(folder).length + 1).replaceAll("\\", "/"));
  return names.filter((name) => !/(^|\/)\./.test(name)).sort().map((name) => [name, readFileSync(join(folder, name))]);
}

if (import.meta.main ?? process.argv[1] === import.meta.filename) {
  const folder = resolve(process.argv[2] ?? ".");
  const { id, version } = JSON.parse(readFileSync(join(folder, "plugin.json"), "utf8"));
  const to = resolve("local", `${id}-${version}.folioplugin`);
  mkdirSync(resolve("local"), { recursive: true });
  writeFileSync(to, packed(filesOf(folder)));
  console.log(to);
}
