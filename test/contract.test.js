// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Holds what the interface and Rust each say about the other.

import test from "node:test";
import assert from "node:assert/strict";
import { ENGINES } from "../src/settings/engines.js";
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

test("the interface knows the engine of every preset, and a blank game has the first", () => {
  const presets = [...read("src-tauri/src/engine/presets.rs").matchAll(/Preset \{ id: "(\w+)", name: "[^"]+", engine: "(\w+)"/g)];
  const engines = new Set(presets.map(([, , engine]) => engine));
  assert.deepEqual(Object.keys(ENGINES).sort(), [...engines].sort());
  assert.equal(blankGame("x").engine, presets[0][1]);
});

test("a plugin can read what its manifest can name, and its types say so", () => {
  const reads = variants("src-tauri/src/plugins/manifest.rs", "Read").sort();
  const types = read("plugins/folio.d.ts");
  assert.deepEqual(all(block(read("src/plugins/reads.js"), "export const READS"), /^ {2}(?:async )?(\w+)[:(]/gm).sort(), reads);
  assert.deepEqual(all(block(types, "export interface Reads"), /^ {2}(\w+)\(/gm).sort(), reads);
  assert.deepEqual(all(read("src/plugins/offer.jsx"), /^ {2}(\w+): \{ label/gm).sort(), reads);
  const asked = all(block(read("src-tauri/src/plugins/sandbox/worker.js"), "const readsOf"), /^ {2}(\w+):/gm);
  assert.deepEqual(asked.sort(), reads);
  const [, kinds] = /export type Kind = (.+);/.exec(types);
  assert.deepEqual(all(kinds, /"(\w+)"/g).sort(), variants("src-tauri/src/kind.rs", "Kind").sort());
  const items = all(types.slice(types.indexOf("export type Item")), /type: "(\w+)"/g);
  assert.deepEqual(items.sort(), all(block(read("src/plugins/items.js"), "const TYPES"), /^ {2}(\w+)[:(]/gm).sort());
});

test("the types of a plugin have the fields of what Rust sends", () => {
  const types = read("plugins/folio.d.ts");
  const material = block(types, "export interface Material");
  const rust = read("src-tauri/src/assets/material.rs");
  const fieldsOf = (name) => all(block(rust, `pub struct ${name} {`), /pub (\w+):/g);
  assert.deepEqual(all(material, /^ {2}(\w+):/gm), fieldsOf("Parameters"));
  for (const [list, name] of [["textures", "Bound"], ["colours", "Tint"], ["numbers", "Amount"], ["switches", "Choice"]]) {
    const [, item] = new RegExp(`^ {2}${list}: \\{ (.+) \\}\\[\\];$`, "m").exec(material);
    assert.deepEqual(all(item.replace(/\{[^}]*\}|Link/g, ""), /(\w+):/g), fieldsOf(name));
  }
});

test("the types of a plugin have the fields of a texture's level", () => {
  const rust = all(block(read("src-tauri/src/views/picture.rs"), "struct Level {"), /^ {4}(\w+):/gm);
  const fields = rust.map((name) => name.replace(/_(\w)/g, (_, letter) => letter.toUpperCase()));
  assert.deepEqual(all(block(read("plugins/folio.d.ts"), "export interface Level"), /^ {2}(\w+):/gm), [...fields, "bytes"]);
});

test("both sides know the script of a plugin by the same name", () => {
  const scriptIn = (path) => /const SCRIPT\b[^=]*= "([^"]+)"/.exec(read(path))[1];
  assert.equal(scriptIn("src/plugins/run.js"), scriptIn("src-tauri/src/plugins/package.rs"));
});

test("a plugin's bytes are asked for in pieces as large as Rust gives", () => {
  const sizeIn = (path, name) => new RegExp(`const ${name}\\b[^=]*= ([^;]+);`).exec(read(path))[1];
  assert.equal(sizeIn("src/plugins/reads.js", "PAGE"), sizeIn("src-tauri/src/views/bytes.rs", "MOST"));
});
