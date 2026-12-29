// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { filled } from "../src/plural.js";
import { find, read, rust, scripts } from "./sources.js";

const english = JSON.parse(read("src/locales/en.json"));

test("every language has the same strings, and none is empty", () => {
  for (const path of find("src/locales/*.json")) {
    const words = JSON.parse(read(path));
    assert.deepEqual(Object.keys(words).sort(), Object.keys(english).sort(), path);
    for (const [key, value] of Object.entries(words)) assert.ok(value.trim(), path + " " + key);
  }
});

test("a text that takes a value has a place for it in every language, in each of its forms", () => {
  for (const path of find("src/locales/*.json"))
    for (const [key, value] of Object.entries(JSON.parse(read(path))))
      for (const form of value.split("|")) assert.equal(form.split("#").length, key.split("#").length, path + " " + key);
});

test("a number takes the form that its language has for it", () => {
  const say = (language, n) => filled(JSON.parse(read(`src/locales/${language}.json`))["# files"], n, language);
  assert.deepEqual([1, 0, 2, 1500].map((n) => say("en", n)), ["1 file", "0 files", "2 files", "1,500 files"]);
  assert.deepEqual([1, 3, 5, 21, 112].map((n) => say("uk", n)), ["1 файл", "3 файли", "5 файлів", "21 файл", "112 файлів"]);
  assert.deepEqual([0, 1, 2_000_000].map((n) => say("fr", n).split(/\s/).at(-1)), ["fichier", "fichier", "fichiers"]);
  assert.equal(say("ja", 1), "1ファイル");
  assert.equal(filled("# | $&", "a#$&b", "en"), " $&");
  assert.equal(filled("Extract #", "a#$&b", "en"), "Extract a#$&b");
});

test("every string the interface asks for exists", () => {
  for (const path of scripts) {
    // Also those of a table, which are looked up as they are shown.
    for (const [, key] of read(path).matchAll(/(?:\bt\(|\b(?:label|many|hint): )"([^"]+)"/g)) assert.ok(Object.hasOwn(english, key), path + " " + key);
  }
});

test("every sentence Rust can show has a translation", () => {
  const names = ["Wuthering Waves", "Neverness to Everness", "Silver Palace", "Zenless Zone Zero", "Unreal Engine 4.26 / 4.27"];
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
