// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { allMarked, isMarked, marked, NO_MARKS, withMarked, withToggled } from "../src/state/marks.js";

const COUNT = 4;
const shown = (marks) => [["a", "b", "c", "d"].filter((path) => isMarked(marks, path)).join(""), marked(marks, COUNT)];

test("files are marked one by one and in a row", () => {
  const one = withToggled(NO_MARKS, "a", 0);
  assert.deepEqual(shown(one), ["a", 1]);
  assert.deepEqual(shown(withMarked(one, ["a", "b", "c"])), ["abc", 3]);
  assert.deepEqual(shown(withToggled(one, "a", 0)), ["", 0]);
  assert.deepEqual(shown(NO_MARKS), ["", 0]);
});

test("a whole list is marked but for the files whose marks are taken away", () => {
  const all = allMarked(withToggled(NO_MARKS, "a", 0));
  assert.deepEqual(shown(all), ["abcd", 4]);
  const less = withToggled(withToggled(all, "b", 1), "c", 2);
  assert.deepEqual(shown(less), ["ad", 2]);
  assert.deepEqual(shown(withMarked(less, ["a", "b"])), ["abd", 3]);
});

test("a row starts from the file that was marked last", () => {
  const marks = withToggled(NO_MARKS, "c", 2);
  assert.deepEqual([marks.last, withMarked(marks, ["d"]).last, allMarked(marks).last], [2, 2, 2]);
});
