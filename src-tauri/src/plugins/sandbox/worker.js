// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What a plugin finds in its sandbox. It shares this place with the plugin, so nothing here protects Folio: what a plugin may
// have of it is decided in src/plugins/answer.js. docs/PLUGINS.md describes it to authors.

/** Returns the reads of one file: that at `path`, or the open one for null. */
const readsOf = (ask, path) => ({
  pixels: (level = null) => ask("pixels", path, level),
  level: (level) => ask("level", path, level),
  geometry: () => ask("geometry", path),
  buffers: () => ask("buffers", path),
  bytes: ({ part = "", offset = 0, length } = {}) => ask("bytes", path, part, offset, length),
  material: () => ask("material", path),
  properties: () => ask("properties", path),
  uses: () => ask("uses", path),
});

/**
 * Takes away the cache, which WebKit shares between all sandboxes: a plugin could leave things there for the next run. A worker
 * of the plugin's own would have it again, so that goes too. It fails if one is still there.
 */
function shutAway() {
  for (const name of ["caches", "Worker"]) {
    for (let held = globalThis; held; held = Object.getPrototypeOf(held)) delete held[name];
    if (name in globalThis) throw new Error(name + " is still there");
  }
}

/** Runs the plugin whose `main.js` the function `load` imports on `file`, and tells `port` what comes of it. */
export async function run(port, { file, language }, load) {
  const waiting = new Map();
  /** The errors that Folio gave the plugin, each with the id of its read. */
  const refused = new Map();
  let last = 0;
  const ask = (read, ...args) =>
    new Promise((resolve, reject) => {
      waiting.set(++last, { resolve, reject });
      port.postMessage({ id: last, read, args });
    });
  port.onmessage = ({ data: { id, value, error } }) => {
    const { resolve, reject } = waiting.get(id);
    waiting.delete(id);
    if (error === undefined) return resolve(value);
    const given = new Error(error);
    refused.set(given, id);
    reject(given);
  };
  const folio = {
    ...readsOf(ask, null),
    open: (path) => readsOf(ask, path),
    asset: (name) => ask("asset", name),
    language,
  };
  try {
    shutAway();
    const { panel } = await load();
    port.postMessage({ items: await panel(file, folio) });
  } catch (error) {
    port.postMessage({ failed: String(error?.message ?? error), of: refused.get(error) });
  }
}
