// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { blankGame, isComplete, withFolder, withFound, withGame, withoutGame } from "../src/state/games.js";

const games = [{ id: "sample" }, { id: "a", name: "A" }];

test("saving a game replaces the one with its id, or adds it", () => {
  assert.deepEqual(withGame(games, { id: "a", name: "B" }), [{ id: "sample" }, { id: "a", name: "B" }]);
  assert.deepEqual(withGame(games, { id: "b" }), [...games, { id: "b" }]);
  assert.deepEqual(withoutGame(games, "a"), [{ id: "sample" }]);
});

test("a game needs a name and a folder", () => {
  const game = blankGame("x");
  assert.equal(isComplete({ ...game, name: " ", folders: ["C:/Paks"] }), false);
  assert.equal(isComplete({ ...game, name: "Game" }), false);
  assert.equal(isComplete({ ...game, name: "Game", folders: ["C:/Paks"] }), true);
});

test("a folder is added or replaced, and never listed twice", () => {
  assert.deepEqual(withFolder(["a", "b"], "c"), ["a", "b", "c"]);
  assert.deepEqual(withFolder(["a", "b"], "c", 0), ["c", "b"]);
  assert.deepEqual(withFolder(["a", "b"], "a", 1), ["a"]);
});

test("a found game is added unless its profile is there already", () => {
  assert.deepEqual(withFound(games, [{ id: "a", name: "Found" }, { id: "b" }]), [...games, { id: "b" }]);
});
