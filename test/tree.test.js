// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { rowsOf, treeMove } from "../src/state/tree.js";

const node = (key, nested = true) => ({ key, nested });
const held = {
  a: { items: [node("a1"), node("a2", false)], count: 2 },
  b: { items: [node("b1", false)], count: 300 },
};
const rows = rowsOf([node("a"), node("b"), node("c")], ({ key }) => "abc".includes(key), ({ key }) => held[key]);

test("a tree shows what its open nodes hold, and a row for what has not loaded", () => {
  assert.deepEqual(
    rows.map(({ key, level }) => [key, level]),
    [
      ["a", 0],
      ["a1", 1],
      ["a2", 1],
      ["b", 0],
      ["b1", 1],
      ["b …", 1],
      ["c", 0],
      ["c …", 1],
    ],
  );
  assert.equal(rows[5].waiting.key, "b");
});

test("arrow keys move through a tree, and open and close its nodes", () => {
  const move = (at, key) => treeMove(rows, at, "Arrow" + key);
  assert.deepEqual([move(0, "Down"), move(4, "Down"), move(6, "Up")], [{ to: 1 }, { to: 6 }, { to: 4 }]);
  assert.deepEqual([move(6, "Down"), move(0, "Up"), move(6, "Right")], [null, null, null]);
  assert.deepEqual([move(0, "Right"), move(2, "Right"), move(1, "Right").toggle.key], [{ to: 1 }, null, "a1"]);
  assert.deepEqual([move(4, "Left"), move(3, "Left").toggle.key], [{ to: 3 }, "b"]);
  assert.equal(treeMove(rows, 0, "Enter"), null);
});
