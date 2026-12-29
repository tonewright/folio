// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What is to be extracted, and how far an extraction is. Every function takes the present state and returns the next.

/**
 * One entry of the queue. Its pick is what Rust extracts: `{ file }`, or `{ files: { query, except } }` for a folder, an
 * archive or a search, however many files that is.
 */
const entry = (pick) => ({ key: JSON.stringify(pick), pick });

export const fileEntry = ({ path, archive }) => entry({ file: { path, archive } });

export const listEntry = ({ archive, folder, text, kind }, except = []) =>
  entry({ files: { query: { archive, folder, text, kind }, except } });

export const folderEntry = (archive, folder) => listEntry({ archive, folder, text: "", kind: null });

/** Returns an entry for each marked file of the list that `query` finds, or one entry if the whole list was marked. */
export const markedEntries = ({ all, paths }, query) =>
  all ? [listEntry(query, [...paths])] : [...paths].map((path) => fileEntry({ path, archive: query.archive }));

/** Returns `entries` with those of `more` that they lack. */
export function withEntries(entries, more) {
  const keys = new Set(entries.map((entry) => entry.key));
  return [...entries, ...more.filter((entry) => !keys.has(entry.key))];
}

export function withoutEntries(entries, gone) {
  const keys = new Set(gone.map((entry) => entry.key));
  return entries.filter((entry) => !keys.has(entry.key));
}

/**
 * An extraction of `entries` to the folder `to` that starts at `now`, in milliseconds. `queued` says whether they are the
 * queue's.
 */
export const started = ({ entries, to, queued }, now) => ({
  entries,
  to,
  queued,
  began: now,
  now,
  progress: { files: 0, done: 0, bytes: 0, problems: 0 },
  /** "running", then "done", "stopped" or "failed". */
  state: "running",
  /** The fault that ended it. */
  error: null,
  /** The files that could not be extracted as asked. */
  listed: [],
});

export const isRunning = (run) => run?.state === "running";

/** Takes the progress that Rust tells. Some of it can arrive after the end. */
export const told = (run, progress, now) => (isRunning(run) ? { ...run, progress, now } : run);

export const ended = (run, { stopped, listed, ...progress }, now) => ({
  ...run,
  now,
  progress,
  listed,
  state: stopped ? "stopped" : "done",
});

export const failed = (run, error, now) => ({ ...run, now, error, state: "failed" });

/** Returns how far a run is: the part done, the seconds it took, the files a second, and the seconds left once that is known. */
export function paceOf({ began, now, progress }) {
  const { files, done } = progress;
  const seconds = (now - began) / 1000;
  const speed = seconds > 0 ? done / seconds : 0;
  return { part: files ? done / files : 0, seconds, speed, left: speed ? (files - done) / speed : null };
}
