import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const src = new URL("../src/", import.meta.url);
const read = (file) => readFileSync(new URL(file, src), "utf8");
const english = JSON.parse(read("locales/en.json"));

test("every supported language covers the same UI strings", () => {
  for (const id of ["en", "zh-CN", "ko", "ja", "de", "fr", "es", "uk"]) {
    const words = JSON.parse(read("locales/" + id + ".json"));
    assert.deepEqual(Object.keys(words).sort(), Object.keys(english).sort(), id);
    for (const [key, value] of Object.entries(words)) assert.ok(value.trim(), id + " " + key);
  }
});

test("literal translation calls have a catalog entry", () => {
  for (const file of readdirSync(src).filter((name) => /\.jsx?$/.test(name))) {
    for (const [, key] of read(file).matchAll(/\bt\("([^"]+)"\)/g)) {
      assert.ok(Object.hasOwn(english, key), file + " " + key);
    }
  }
});
