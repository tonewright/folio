// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { find, read, scripts } from "./sources.js";

const english = JSON.parse(read("src/locales/en.json"));
const rust = find("src-tauri/src/*.rs")
  .filter((path) => !path.endsWith("/tests.rs"))
  .map((path) => read(path).split("#[cfg(test)]\nmod tests {")[0].replace(/^\s*\/\/.*$/gm, ""))
  .join("\n");

test("every language has the same strings, and none is empty", () => {
  for (const path of find("src/locales/*.json")) {
    const words = JSON.parse(read(path));
    assert.deepEqual(Object.keys(words).sort(), Object.keys(english).sort(), path);
    for (const [key, value] of Object.entries(words)) assert.ok(value.trim(), path + " " + key);
  }
});

test("every string the interface asks for exists", () => {
  for (const path of scripts) {
    for (const [, key] of read(path).matchAll(/\bt\("([^"]+)"\)/g)) assert.ok(Object.hasOwn(english, key), path + " " + key);
  }
});

test("every sentence Rust can show has a translation", () => {
  const names = ["Wuthering Waves", "Neverness to Everness", "Silver Palace"];
  const internal = ["Folio could not start"];
  const known = [...Object.keys(english), ...names, ...internal];
  for (const [, text] of rust.matchAll(/"([A-Z][^"\\]* [^"\\]*)"/g)) {
    if (text !== "IMAGENAME eq {image}") assert.ok(known.includes(text), text);
  }
});

test("no string is left that nothing shows", () => {
  const code = scripts.map(read).join("\n") + rust;
  for (const key of Object.keys(english)) assert.ok(code.includes('"' + key + '"'), key);
});
