// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Every call to Rust. The commands are in src-tauri/src/commands.rs.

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

/** Returns `{ count, paths }`: how many paths match `query`, and `limit` of them from `offset` on. */
export const searchPaths = ({ query, packages, offset, limit }) => invoke("search", { query, packages, offset, limit });

/** Returns what the viewer shows of a file, as `Header` in src-tauri/src/packet.rs describes, with its `bytes`. */
export const readPreview = async (path) => readPacket(await invokeBytes("preview", { path }));

/** Returns a small preview of each path, by path, with null for a package that cannot be read. */
export const readThumbnails = async (paths) => readPackets(await invokeBytes("thumbnails", { paths }), paths);
