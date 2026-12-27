// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { allMarked, NO_MARKS, withToggled } from "../src/state/marks.js";
import {
  ended,
  failed,
  fileEntry,
  folderEntry,
  isRunning,
  markedEntries,
  paceOf,
  started,
  told,
  withEntries,
  withoutEntries,
} from "../src/state/queue.js";

const [a, b] = ["Game/a", "Game/b"].map((path) => fileEntry({ path, archive: null }));
const query = { archive: 2, folder: "Game/", text: "", kind: "mesh" };

test("a thing is queued once, but the same file of another archive is another thing", () => {
  const older = fileEntry({ path: "Game/a", archive: 1 });
  assert.deepEqual(withEntries([a], [fileEntry({ archive: null, path: "Game/a" }), b, older]), [a, b, older]);
  assert.deepEqual(withoutEntries([a, b, older], [a, older]), [b]);
});

test("marked files are one entry each, and a whole list is one entry however long", () => {
  const two = withToggled(withToggled(NO_MARKS, "Game/a", 0), "Game/b", 1);
  assert.deepEqual(
    markedEntries(two, query).map((entry) => entry.pick),
    ["Game/a", "Game/b"].map((path) => ({ file: { path, archive: 2 } })),
  );
  const [entry, ...others] = markedEntries(withToggled(allMarked(NO_MARKS), "Game/b", 1), query);
  assert.deepEqual([entry.pick, others], [{ files: { query, except: ["Game/b"] } }, []]);
});

test("a folder marked whole is the same entry as the folder", () => {
  assert.equal(markedEntries(allMarked(NO_MARKS), { ...query, kind: null })[0].key, folderEntry(2, "Game/").key);
});

const run = started({ entries: [a], to: "D:/Out", queued: true }, 1000);
const half = { files: 10, done: 5, bytes: 70, problems: 0 };

test("the pace tells the time left, once a file is done", () => {
  assert.deepEqual(paceOf(run), { part: 0, seconds: 0, speed: 0, left: null });
  assert.deepEqual(paceOf(told(run, half, 3000)), { part: 0.5, seconds: 2, speed: 2.5, left: 2 });
});

test("what an extraction tells after its end changes nothing", () => {
  const summary = { ...half, stopped: true, listed: [] };
  for (const [over, state] of [
    [ended(run, summary, 4000), "stopped"],
    [ended(run, { ...summary, stopped: false }, 4000), "done"],
    [failed(run, "The disk is full.", 4000), "failed"],
  ]) {
    assert.deepEqual([over.state, isRunning(over)], [state, false]);
    assert.equal(told(over, half, 5000), over);
  }
  assert.deepEqual(ended(run, summary, 4000).progress, half);
});
