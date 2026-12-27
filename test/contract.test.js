// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Holds what the interface and Rust each say about the other.

import test from "node:test";
import assert from "node:assert/strict";
import { blankGame } from "../src/state/games.js";
import { folderEntry } from "../src/state/queue.js";
import { read, scripts } from "./sources.js";

const all = (text, pattern) => [...text.matchAll(pattern)].map(([, name]) => name);
/** Returns the text between `start` and the next line that is only a closing brace. */
const block = (text, start) => text.slice(text.indexOf(start)).split(/\n\}/)[0];

test("the interface calls every command of Rust, and only from its backend", () => {
  const called = all(read("src/backend/backend.js"), /\binvoke(?:Bytes)?\("(\w+)"/g);
  assert.deepEqual(called.sort(), all(read("src-tauri/src/main.rs"), /commands::(\w+)[,\n]/g).sort());
  const callers = scripts.filter((path) => read(path).includes("@tauri-apps/api/core"));
  assert.deepEqual(callers, ["src/backend/backend.js"]);
});

/** Returns the variants of an enum in lower case. */
const variants = (path, name) => all(block(read(path), "pub enum " + name), /^ {4}(\w+),$/gm).map((v) => v.toLowerCase());

test("the interface knows every kind of file and every view", () => {
  const kinds = all(block(read("src/files/kinds.js"), "export const KINDS"), /^ {2}(\w+):/gm);
  assert.deepEqual(kinds.sort(), variants("src-tauri/src/kind.rs", "Kind").sort());
  const views = all(block(read("src/viewer/views.js"), "export const VIEWS"), /^ {2}(\w+):/gm);
  assert.deepEqual(views.sort(), variants("src-tauri/src/views/mod.rs", "View").sort());
});

test("a pick has the fields that Rust reads", () => {
  const { files } = folderEntry(1, "Game/").pick;
  const picks = block(read("src-tauri/src/extract/picks.rs"), "pub enum Pick").split("Files {")[1];
  assert.deepEqual(Object.keys(files), all(picks, /^ {8}(\w+):/gm));
  const query = block(read("src-tauri/src/catalogue/query.rs"), "pub struct Query");
  assert.deepEqual(Object.keys(files.query), all(query, /pub (\w+):/g));
});

test("a blank game has the fields of Rust's profile", () => {
  const fields = all(block(read("src-tauri/src/profiles.rs"), "pub struct Profile"), /pub (\w+):/g);
  assert.deepEqual(Object.keys(blankGame("x")).sort(), fields.sort());
});

test("the interface names every engine preset", () => {
  const named = all(block(read("src/settings/profile-fields.jsx"), "const engines"), /^ {2}(\w+):/gm);
  assert.deepEqual(named.sort(), variants("src-tauri/src/engine.rs", "Engine").sort());
});
