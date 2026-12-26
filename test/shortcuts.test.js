// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { shortcut } from "../src/app/shortcuts.js";

const library = { opened: true, filterable: true };
const filter = { ...library, writing: true, inFilter: true };
const press = (key, at, held = {}) => shortcut({ key, ...held }, at);
const ctrl = { ctrlKey: true };

test("typing on a list filters it, and in settings finds a game", () => {
  assert.equal(press("j", library), "type");
  assert.equal(press("j", { editing: true }), "findGame");
  for (const at of [filter, { opened: true }, { editing: true, writing: true }, {}]) assert.equal(press("j", at), null);
  for (const held of [ctrl, { altKey: true }, { metaKey: true }]) assert.equal(press("j", library, held), null);
  assert.equal(press(" ", library), null);
});

test("the filter's own keys work only in it", () => {
  assert.deepEqual([press("Enter", filter), press("ArrowDown", filter)], ["openFirst", "enterList"]);
  assert.deepEqual([press("Enter", library), press("ArrowDown", library)], [null, null]);
  assert.deepEqual([press("/", library), press("f", library, ctrl), press("/", filter)], ["filter", "filter", null]);
});

test("escape works wherever a game is open but in settings", () => {
  assert.deepEqual([press("Escape", filter), press("Escape", { opened: true })], ["escape", "escape"]);
  assert.deepEqual([press("Escape", { ...library, editing: true }), press("Escape", {})], [null, null]);
});

test("only the palette opens while something else takes the keys", () => {
  const blocked = { ...library, blocked: true };
  assert.deepEqual([press("K", blocked, ctrl), press("j", blocked), press("Escape", blocked)], ["palette", null, null]);
  assert.equal(press("k", library, { ...ctrl, isComposing: true }), null);
});
