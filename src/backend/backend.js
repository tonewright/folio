// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Every call to Rust. The commands are in src-tauri/src/commands.rs, and the shapes they return beside what they read.
//
// A file is `{ path, archive }`: `archive` is the number of the archive to read it from, or null for the file that the game
// sees. A command that returns many things takes an offset and a limit, and returns `{ count, items }`.

import { invoke } from "@tauri-apps/api/core";
import { readPacket, readPackets } from "./packet";

/** Runs a command that returns bytes. */
const invokeBytes = async (command, args) => new Uint8Array(await invoke(command, args));

/** Returns the sample's profile. */
export const findSample = () => invoke("sample");

/** Returns the profiles of the games found on this PC, which can take a while with a slow drive. */
export const findGames = () => invoke("games");

/** Closes the open game, opens `profile` and returns what was found. */
export const mountGame = (profile) => invoke("mount", { profile });

export const closeGame = () => invoke("close");

/** Returns the folders directly inside `folder` as `{ path, files, nested }`. `archive` is as a file's. */
export const findFolders = (archive, folder) => invoke("folders", { archive, folder });

/** Returns the paths that match `query`, which is `{ archive, folder, text, kind }`. */
export async function searchFiles(query, offset, limit) {
  const { count, paths } = await invoke("search", { query, offset, limit });
  return { count, items: paths };
}

/** Returns the place of the file at `path` among those that match `query`, or null. */
export const findPlace = (query, path) => invoke("place", { query, path });

/** Returns how many files below the folder of `query` are of each kind, or null if there are too many to tell. */
export const countKinds = (query) => invoke("kinds", { query });

/** Returns `{ kind, width, height, bytes }` for each file, or null for one that cannot be read. */
export const readThumbnails = async (files) => readPackets(await invokeBytes("thumbnails", { files }));

/** Returns what is known of a file before any view of it is read. */
export const readAbout = (file) => invoke("about", { file });

export const readPicture = async (file) => readPacket(await invokeBytes("picture", { file }));
export const readModel = async (file) => readPacket(await invokeBytes("model", { file }));
export const readMaterial = (file) => invoke("material", { file });
export const readImage = async (file) => readPacket(await invokeBytes("image", { file }));
export const readUses = (file) => invoke("uses", { file });

/** Returns a text file as `{ encoding, text }`. */
export async function readText(file) {
  const { encoding, bytes } = readPacket(await invokeBytes("text", { file }));
  return { encoding, text: new TextDecoder().decode(bytes) };
}

/** Returns the nodes inside the node `parent`, or those that hold `text` if it is not empty. */
export async function readNodes(file, { parent = null, text = "" }, offset, limit) {
  const { count, nodes } = await invoke("nodes", { file, parent, text, offset, limit });
  return { count, items: nodes };
}

/** Returns the `columns` of a data table and the `count` of its rows. */
export const readTable = (file) => invoke("table", { file });

/** Returns the rows that hold `text`. */
export async function readRows(file, text, offset, limit) {
  const { count, rows } = await invoke("rows", { file, text, offset, limit });
  return { count, items: rows };
}

/** Returns bytes of one `part` of a file: an extension that `readAbout` gave, or empty for the file itself. */
export const readBytes = (file, part, offset, length) => invokeBytes("bytes", { file, part, offset, length });

/** Returns `[offset, length]` of the first match from `offset` on, or null. */
export const findBytes = (file, part, text, offset) => invoke("find", { file, part, text, offset });
