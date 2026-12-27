// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { shortcut } from "../src/app/shortcuts.js";

const list = { opened: true };
const file = { ...list, viewing: true };
const field = { ...list, writing: true, inFind: true };
const press = (key, at, held = {}) => shortcut({ key, ...held }, at);
const ctrl = { ctrlKey: true };
const alt = { altKey: true };

test("typing finds files, and in settings a game", () => {
  assert.equal(press("j", list), "type");
  assert.equal(press("j", { editing: true }), "findGame");
  for (const at of [field, { editing: true, writing: true }, {}]) assert.equal(press("j", at), null);
  for (const held of [ctrl, alt, { metaKey: true }]) assert.equal(press("j", list, held), null);
  assert.equal(press(" ", list), null);
});

test("the keys of the field that finds files work only in it", () => {
  assert.deepEqual([press("Enter", field), press("ArrowDown", field)], ["openFirst", "enterList"]);
  assert.deepEqual([press("Enter", list), press("ArrowDown", list)], [null, null]);
  assert.deepEqual([press("/", list), press("f", list, ctrl), press("/", field)], ["find", "find", null]);
});

test("arrow keys step through the list beside an open file, but not while something is typed", () => {
  assert.deepEqual([press("ArrowDown", file), press("ArrowUp", file)], ["next", "previous"]);
  assert.equal(press("ArrowDown", { ...file, writing: true }), null);
  assert.equal(shortcut({ key: "ArrowDown", defaultPrevented: true }, file), null);
  assert.equal(press("f", { ...file, writing: true }, ctrl), "findInFile");
});

test("ctrl+a marks the list, but not beside an open file or while something is typed", () => {
  const listing = { ...list, listing: true };
  assert.equal(press("a", listing, ctrl), "markAll");
  for (const at of [file, { ...listing, writing: true }, { ...listing, blocked: true }]) assert.equal(press("a", at, ctrl), null);
});

test("alt with an arrow key goes back and forward", () => {
  assert.deepEqual([press("ArrowLeft", field, alt), press("ArrowRight", list, alt)], ["back", "forward"]);
  assert.equal(press("ArrowLeft", { editing: true }, alt), null);
});

test("escape works wherever a game is open but in settings", () => {
  assert.deepEqual([press("Escape", field), press("Escape", list)], ["escape", "escape"]);
  assert.deepEqual([press("Escape", { ...list, editing: true }), press("Escape", {})], [null, null]);
});

test("only the palette opens while something else takes the keys", () => {
  const blocked = { ...list, blocked: true };
  assert.deepEqual([press("K", blocked, ctrl), press("j", blocked), press("Escape", blocked)], ["palette", null, null]);
  assert.equal(press("k", list, { ...ctrl, isComposing: true }), null);
});
