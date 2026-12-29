// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Answers a plugin while it runs on one file. Every rule of what it may have is here, as nothing in its sandbox can be trusted.

/** The most that a plugin can ask for in one run. */
const ASKS = 1_000;

/**
 * Listens to the plugin at the other end of `port`. `reads` are those of reads.js, `allowed` the names of those in its
 * manifest, `file` the open file, and `assets` its own files by name.
 * `busy(true)` and `busy(false)` tell when Folio works for the plugin. Calls `done(items, failure)` once.
 *
 * It reads one thing at a time, so that a plugin cannot fill the memory with all it asks for at once. Returns a function that
 * drops what is still asked for.
 */
export function answer(port, { reads, allowed, file, assets, busy }, done) {
  /** The paths that Folio itself has told the plugin of by `uses`. It can read no others. */
  const known = new Set();
  let asks = 0;

  async function valueOf(read, args) {
    if (read === "asset") return assets.get(args[0]) ?? null;
    if (!Object.hasOwn(reads, read)) throw new Error("Folio has nothing of this name");
    if (!allowed.includes(read)) throw new Error(`Add "${read}" to the reads in plugin.json`);
    const [path, ...rest] = args;
    if (path !== null && !(allowed.includes("uses") && known.has(path)))
      throw new Error("A plugin can open only the files that uses() returned");
    const value = await reads[read](path === null ? file : { path, archive: null }, ...rest);
    if (read === "uses") for (const { path } of value) if (path) known.add(path);
    return value;
  }

  let last = Promise.resolve();
  let ended = false;
  async function reply({ id, read, args }) {
    try {
      if (!ended) port.postMessage({ id, value: await valueOf(read, args) });
    } catch (error) {
      port.postMessage({ id, error: String(error?.message ?? error) });
    } finally {
      busy(false);
    }
  }
  const end = () => {
    ended = true;
    port.onmessage = null;
  };
  port.onmessage = ({ data }) => {
    if (data?.read) {
      if (++asks > ASKS) return end(), done(null, "A plugin can ask Folio for 1,000 things at most");
      busy(true);
      last = last.then(() => reply({ ...data, args: Array.isArray(data.args) ? data.args : [] }));
      return;
    }
    end();
    done(data?.items, data?.failed === undefined ? null : String(data.failed));
  };
  return end;
}
