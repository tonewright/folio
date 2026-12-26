// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { filterOf, libraryQuery, START, steps } from "../src/state/browser.js";

/** Applies steps in turn, each `[name, ...arguments]`. */
const after = (...calls) => calls.reduce((state, [name, ...args]) => steps[name](state, ...args), START);

test("back and forward retrace the files opened from one another", () => {
  const there = after(["open", "a"], ["open", "b"], ["open", "c"]);
  const back = steps.back(steps.back(there));
  assert.deepEqual([back.path, back.past, back.future], ["a", [], ["b", "c"]]);
  const forward = steps.forward(back);
  assert.deepEqual([forward.path, forward.past, forward.future], ["b", ["a"], ["c"]]);
  assert.deepEqual(steps.open(forward, "d").future, []);
  assert.equal(steps.forward(there), there);
});

test("back from the first file returns to the list it came from", () => {
  for (const list of ["library", "recent"]) assert.equal(after(["show", list], ["open", "a"], ["back"]).screen, list);
  const again = after(["open", "a"], ["open", "b"], ["show", "library"], ["open", "c"]);
  assert.deepEqual([again.past, again.origin], [[], "library"]);
});

test("recent files are the latest first, each once", () => {
  assert.deepEqual(after(["open", "a"], ["open", "b"], ["open", "a"]).recents, ["a", "b"]);
  const many = after(...Array.from({ length: 50 }, (_, i) => ["open", "file" + i]));
  assert.deepEqual([many.recents.length, many.recents[0]], [40, "file49"]);
});

test("each screen keeps its own filter, and the library's starts at the first page", () => {
  const state = after(["turn", 3], ["filter", "jade"], ["show", "recent"], ["startFilter", "x"], ["startFilter", "y"]);
  assert.deepEqual([filterOf(state), libraryQuery(state), state.page], ["xy", "jade", 0]);
});

test("the filter narrows a search from the palette, which looks through every file", () => {
  const state = after(["filter", "old"], ["show", "report"], ["narrow", "art"], ["filter", "jade"]);
  assert.deepEqual([state.screen, state.packages, libraryQuery(state)], ["library", false, "art jade"]);
});

test("escape leaves the filter, then the search, then the screen", () => {
  let state = after(["narrow", "art"], ["filter", "jade"]);
  state = steps.escape(state);
  assert.equal(libraryQuery(state), "art");
  state = steps.escape(state);
  assert.equal(libraryQuery(state), "");
  assert.equal(steps.escape(state), state);
  assert.equal(after(["show", "report"], ["escape"]).screen, "library");
});

test("escape leaves a file at once and keeps the filter that found it", () => {
  const state = after(["show", "recent"], ["startFilter", "jade"], ["open", "a"], ["escape"]);
  assert.deepEqual([state.screen, filterOf(state)], ["recent", "jade"]);
});

test("settings return to the screen before them", () => {
  const state = after(["show", "report"], ["showSettings"], ["showSettings", "new"], ["leaveSettings"]);
  assert.equal(state.screen, "report");
});

test("a game starts in its library, or in its archives if they hold nothing", () => {
  const preferred = { packages: true, grid: true };
  const start = (files, packages) => {
    const { screen, packages: only, grid } = after(["open", "a"], ["reset"], ["start", { files, packages }, preferred]);
    return [screen, only, grid];
  };
  assert.deepEqual(start(9, 3), ["library", true, true]);
  assert.deepEqual(start(9, 0), ["library", false, false]);
  assert.deepEqual(start(0, 0), ["report", false, false]);
});

test("a new game forgets the last one but not how the library is laid out", () => {
  assert.deepEqual(after(["open", "a"], ["narrow", "b"], ["setGrid", false], ["reset"]), { ...START, grid: false });
});

test("a game that opens behind the settings waits there", () => {
  const report = { files: 0, packages: 0 };
  const state = after(["showSettings", "new"], ["start", report, { packages: true, grid: true }]);
  assert.deepEqual([state.screen, steps.leaveSettings(state).screen], ["new", "report"]);
});

test("a file asked for on a screen opens only while it shows", () => {
  assert.equal(after(["openFrom", "library", "a"]).path, "a");
  assert.equal(after(["show", "report"], ["openFrom", "library", "a"]).screen, "report");
});
