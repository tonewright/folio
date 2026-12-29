// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { detailsOf, faultOf, failure, SENTENCES } from "../src/faults.js";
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

test("every fault of Rust has a sentence, and every sentence is of a fault", () => {
  const [, held] = /pub enum Fault \{([^}]+)\}/.exec(rust);
  const known = [...held.matchAll(/^ {4}(\w+),$/gm)].map(([, name]) => name.replace(/(?!^)[A-Z]/g, "-$&").toLowerCase());
  const code = scripts.filter((path) => path !== "src/faults.js").map(read).join("\n");
  const own = Object.keys(SENTENCES).filter((name) => code.includes('"' + name + '"') && !known.includes(name));
  assert.deepEqual(Object.keys(SENTENCES).sort(), [...known, ...own].sort());
  assert.ok(known.length > 50);
});

test("a sentence on a fault is short and in a player's words", () => {
  for (const text of Object.values(SENTENCES)) {
    assert.ok(Object.hasOwn(english, text), text);
    assert.match(text, /^[A-Z][^!:]*\.$/, text);
    assert.ok(text.length <= 100 && text.split(/\. /).length <= 2, text);
    assert.doesNotMatch(text, /cannot|can't|failed to|\b(invalid|malformed|error|please|sorry)\b/i, text);
  }
});

test("a fault keeps its code and its cause, and whatever else is thrown is a mistake of Folio", () => {
  assert.deepEqual(faultOf(failure("damaged-model", "m_Bones")), { code: "damaged-model", cause: "m_Bones" });
  assert.deepEqual(faultOf(failure("no-game")), { code: "no-game", cause: null });
  for (const thrown of [new Error("odd"), "odd"]) assert.deepEqual(faultOf(thrown), { code: "internal", cause: "odd" });
  assert.equal(faultOf(new DOMException("gone", "AbortError")).code, "internal");
  assert.equal(detailsOf({ code: "no-game", cause: null }, "Game/A.uasset", "1.0"), "Code: no-game\nFile: Game/A.uasset\nFolio: 1.0");
});

test("Rust leaves every sentence to the interface", () => {
  const names = ["Wuthering Waves", "Neverness to Everness", "Silver Palace", "Zenless Zone Zero", "Unreal Engine 4.26 / 4.27"];
  const internal = ["Folio could not start", "UTF-16 LE", "UTF-16 BE"];
  const presets = ["Most Unreal Engine games", "Unity 2019 or later"];
  // A slash without a space beside it is in the path of a game.
  const texts = [...rust.matchAll(/"([A-Z][^"\\]* [^"\\]*)"/g)].map(([, text]) => text).filter((text) => !/\S\/\S/.test(text));
  for (const text of texts) assert.ok([...names, ...internal, ...presets].includes(text), text);
  for (const text of presets) assert.ok(Object.hasOwn(english, text), text);
});

test("no string is left that nothing shows", () => {
  const code = scripts.map(read).join("\n") + rust;
  for (const key of Object.keys(english)) assert.ok(code.includes('"' + key + '"'), key);
});
