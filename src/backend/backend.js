// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Every call to Rust. The commands are in src-tauri/src/commands.rs, and the shapes they return beside what they read.
//
// A file is `{ path, archive }`: `archive` is the number of the archive to read it from, or null for the file that the game
// sees. A command that returns many things takes an offset and a limit, and returns `{ count, items }`.
//
// One that fails throws an error with the `code` and the `cause` that src/faults.js knows.

import { Channel, convertFileSrc, invoke as ask } from "@tauri-apps/api/core";
import { failure, faultOf, isKnown } from "../faults";
import { cutter, readJson, readPacket, readPackets } from "./packet";

/** Runs a command. */
const invoke = (command, args) =>
  ask(command, args).catch((error) => {
    // What Tauri itself refuses never reaches Rust's log.
    if (!isKnown(error) && command !== "note") note(`${command}: ${error}`);
    const { code, cause } = faultOf(error);
    throw failure(code, cause);
  });
/** Runs a command that returns bytes. */
const invokeBytes = async (command, args) => new Uint8Array(await invoke(command, args));

/** Returns the profiles of the games found on this PC, which can take a while with a slow drive. */
export const findGames = () => invoke("games");

/** Returns the engine presets that a profile can name, as `{ id, name, engine }`. */
export const findPresets = () => invoke("presets");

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

/** Returns the pixels of a texture: of the `level` with this number, or for null of the largest that is not too large. */
export const readPicture = async (file, level = null) => readPacket(await invokeBytes("picture", { file, level }));
/** Returns the `bytes` of a level as the game stores them, and what they are. There are none if it is not installed. */
export const readLevel = async (file, level) => readPacket(await invokeBytes("level", { file, level }));
export const readModel = async (file) => readPacket(await invokeBytes("model", { file }));

/**
 * Returns the numbers of a mesh: `positions` and `normals`, three for each vertex, each of the sets of `coordinates`, two for
 * each, and the `indices`, three for each triangle. `parts` are the triangles of each material, `up` is "y" or "z", and
 * `metre` how many units make one.
 */
export async function readGeometry(file) {
  const { bytes, vertices, coordinates: sets, corners, ...rest } = readPacket(await invokeBytes("geometry", { file }));
  const next = cutter(bytes);
  const take = (Type, count) => new Type(next(count * 4).buffer);
  const [positions, normals] = [take(Float32Array, vertices * 3), take(Float32Array, vertices * 3)];
  const coordinates = Array.from({ length: sets }, () => take(Float32Array, vertices * 2));
  return { positions, normals, coordinates, indices: take(Uint32Array, corners), ...rest };
}

/** Returns the buffers of each mesh of a model, as the game hands them to the graphics card. */
export async function readBuffers(file) {
  const { meshes, bytes } = readPacket(await invokeBytes("buffers", { file }));
  const next = cutter(bytes);
  const cut = ({ holds, size }) => ({ holds, bytes: next(size) });
  return meshes.map(({ name, moved, buffers }) => ({ name, moved, buffers: buffers.map(cut) }));
}

/** Returns `{ paths, first }`: the animations that fit a model, or the models that an animation fits. `first` is to show first. */
export const readPartners = (file) => invoke("partners", { file });

/**
 * Returns `count` samples of `animation` from `first` on, posed for `model`: the `rate` in samples a second, how many
 * `samples` there are in all, and the `matrices` that Scena poses each bone by, sample by sample.
 */
export async function readMotion(model, animation, first, count) {
  const { bytes, ...motion } = readPacket(await invokeBytes("motion", { model, animation, first, count }));
  return { ...motion, matrices: new Float32Array(bytes.slice().buffer) };
}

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

/** Returns every object of an asset with its properties. */
export const readProperties = async (file) => readJson(await invokeBytes("properties", { file }));

/** Returns the `columns` of a data table and the `count` of its rows. */
export const readTable = (file) => invoke("table", { file });

/** Returns the rows that hold `text`. */
export async function readRows(file, text, offset, limit) {
  const { count, rows } = await invoke("rows", { file, text, offset, limit });
  return { count, items: rows };
}

/** Returns bytes of one `part` of a file: a name that `readAbout` gave, or empty for the file itself. */
export const readBytes = (file, part, offset, length) => invokeBytes("bytes", { file, part, offset, length });

/** Returns `[offset, length]` of the first match from `offset` on, or null. */
export const findBytes = (file, part, text, offset) => invoke("find", { file, part, text, offset });

/**
 * Returns how much `picks` are, as `{ total, picks }` with `{ files, bytes }` for all of them and for each. A pick is
 * `{ file }`, or `{ files: { query, except } }` for every file that a query finds but for some paths.
 */
export const measurePicks = (picks) => invoke("measure", { picks });

/**
 * Extracts `picks` to the folder `to`, and calls `tell` with `{ files, done, bytes, problems }` a few times a second. Returns
 * the last of these once it ends, with `stopped` and `listed`, the files that could not be extracted as asked.
 *
 * `options` is `{ format, textures }`: `original` or `ready`, and `png` or `dds`.
 */
export function extractPicks(picks, to, options, tell) {
  const progress = new Channel();
  progress.onmessage = tell;
  return invoke("extract", { picks, to, options, progress });
}

export const stopExtracting = () => invoke("stop");

/** Shows the folder `to` in the file manager. */
export const showFolder = (to) => invoke("show", { to });
/** Shows Folio's log in the file manager. */
export const showLog = () => invoke("show_log");
/** Writes a mistake of the interface to the log. Those of Rust are there already. */
export const note = (error) => write({ code: "internal", cause: error?.stack ?? String(error) }, null);
/** Writes to the log why the plugin `id` failed. */
export const notePlugin = (id, { code, cause }) => write({ code, cause }, id);
const write = (failure, plugin) => invoke("note", { failure, plugin }).catch(() => {});

/** The address of the page that a plugin runs in, which src-tauri/src/plugins/sandbox answers. */
export const sandboxUrl = convertFileSrc("", "plugin");

/**
 * Returns the `plugins` on this PC, the `folder` they lie in, and whether Windows `opens` packed ones with Folio, or null on another system. A plugin is
 * `{ id, manifest, problem, sum, on, changed, own }`, as src-tauri/src/plugins/store.rs has it.
 */
export const findPlugins = () => invoke("plugins");

/** Returns the path of the packed plugin that Folio was started with, or null. */
export const askedPlugin = () => invoke("plugin_asked");

/** Reads the packed plugin at `path`: its `manifest` and `sum`, the manifest it `replaces` or null, and what `more` it reads. */
export const readOffer = (path) => invoke("plugin_offer", { path });
/** Adds and turns on the plugin that was offered with `sum`. */
export const addPlugin = (path, sum) => invoke("plugin_add", { path, sum });

/** Turns a plugin on, with the files of `sum`, or off for null. */
export const allowPlugin = (id, sum) => invoke("plugin_allow", { id, sum });
export const removePlugin = (id) => invoke("plugin_remove", { id });
/** Has Windows open packed plugins with Folio, or no longer. */
export const openPlugins = (ours) => invoke("plugin_opens", { ours });

/** Returns the files of a plugin that is on, by their names. */
export async function readPlugin(id) {
  const { files, bytes } = readPacket(await invokeBytes("plugin_files", { id }));
  const next = cutter(bytes);
  return new Map(files.map(([name, size]) => [name, next(size)]));
}
