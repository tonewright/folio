// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Holds what the interface and Rust each say about the other.

import test from "node:test";
import assert from "node:assert/strict";
import { blankGame } from "../src/state/games.js";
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

test("a blank game has the fields of Rust's profile", () => {
  const fields = all(block(read("src-tauri/src/profiles.rs"), "pub struct Profile"), /pub (\w+):/g);
  assert.deepEqual(Object.keys(blankGame("x")).sort(), fields.sort());
});

test("the interface names every engine preset", () => {
  const presets = all(block(read("src-tauri/src/engine.rs"), "pub enum Engine"), /^ {4}(\w+),$/gm);
  const named = all(block(read("src/settings/settings.jsx"), "const engines"), /^ {2}(\w+):/gm);
  assert.deepEqual(named.sort(), presets.map((name) => name.toLowerCase()).sort());
});
