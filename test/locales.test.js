// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { find, read, rust, scripts } from "./sources.js";

const english = JSON.parse(read("src/locales/en.json"));

test("every language has the same strings, and none is empty", () => {
  for (const path of find("src/locales/*.json")) {
    const words = JSON.parse(read(path));
    assert.deepEqual(Object.keys(words).sort(), Object.keys(english).sort(), path);
    for (const [key, value] of Object.entries(words)) assert.ok(value.trim(), path + " " + key);
  }
});

test("every string the interface asks for exists", () => {
  for (const path of scripts) {
    // Also those of a table, which are looked up as they are shown.
    for (const [, key] of read(path).matchAll(/(?:\bt\(|\b(?:label|many): )"([^"]+)"/g)) assert.ok(Object.hasOwn(english, key), path + " " + key);
  }
});

test("every sentence Rust can show has a translation", () => {
  const names = ["Wuthering Waves", "Neverness to Everness", "Silver Palace"];
  const internal = ["Folio could not start", "UTF-16 LE", "UTF-16 BE"];
  const known = [...Object.keys(english), ...names, ...internal];
  for (const [, text] of rust.matchAll(/"([A-Z][^"\\]* [^"\\]*)"/g)) {
    assert.ok(known.includes(text), text);
  }
});

test("no string is left that nothing shows", () => {
  const code = scripts.map(read).join("\n") + rust;
  for (const key of Object.keys(english)) assert.ok(code.includes('"' + key + '"'), key);
});
