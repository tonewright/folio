// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { blankGame, isComplete, withFolder, withFolders, withPreset, withFound, withGame, withoutGame } from "../src/state/games.js";

const games = [{ id: "other" }, { id: "a", name: "A" }];

test("saving a game replaces the one with its id, or adds it", () => {
  assert.deepEqual(withGame(games, { id: "a", name: "B" }), [{ id: "other" }, { id: "a", name: "B" }]);
  assert.deepEqual(withGame(games, { id: "b" }), [...games, { id: "b" }]);
  assert.deepEqual(withoutGame(games, "a"), [{ id: "other" }]);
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

test("another preset keeps the files of a profile only for the same engine", () => {
  const presets = [{ id: "stock", engine: "unreal" }, { id: "ue4", engine: "unreal" }, { id: "unity", engine: "unity" }];
  const game = { ...blankGame("x"), keyfile: "keys.txt" };
  assert.deepEqual(withPreset(game, "ue4", presets), { engine: "ue4" });
  assert.deepEqual(withPreset(game, "unity", presets), { engine: "unity", keyfile: "", mappings: "" });
});

test("a found game is added unless its profile is there already", () => {
  assert.deepEqual(withFound(games, [{ id: "a", name: "Found" }, { id: "b" }]), [...games, { id: "b" }]);
});

test("a profile with only the Paks folder of a found game gets its other folders, and an edited one stays", () => {
  const found = [{ id: "a", folders: ["C:\\Content", "C:\\Saved"] }];
  const after = (...folders) => withFolders([{ id: "a", keyfile: "k", folders }], found)[0];
  assert.deepEqual(after("C:\\Content\\Paks"), { id: "a", keyfile: "k", folders: found[0].folders });
  assert.deepEqual(after("C:\\Content\\Paks", "D:\\Mine").folders, ["C:\\Content\\Paks", "D:\\Mine"]);
});
