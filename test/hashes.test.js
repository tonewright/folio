// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The numbers wanted are those of Libretto, which hashes textures and models for Overtone and Timbre.

import test from "node:test";
import assert from "node:assert/strict";
import { bufferHash, dhash, panel, textureHash, WORDS } from "../plugins/hashes/main.js";
import { itemsOf } from "../src/plugins/items.js";
import { find, read } from "./sources.js";

/** Returns bytes that Libretto's tests make too. */
const made = (count, seed) =>
  Uint8Array.from({ length: count }, (_, i) => {
    const n = (Math.imul(i, 2654435761) + seed) >>> 0;
    return (n << 7) | (n >>> 25);
  });

function picture(width, height, pixel) {
  const rgba = new Uint8ClampedArray(width * height * 4);
  for (let i = 0; i < width * height; i++) rgba.set(pixel(i % width, Math.floor(i / width)), i * 4);
  return { width, height, rgba };
}

test("a buffer's hash depends on what the engine does with it", () => {
  const places = { holds: "position", bytes: made(60, 4) };
  assert.equal(bufferHash(places, true, "unreal"), "1b051020");
  const indices = { holds: "index", bytes: new Uint8Array(Uint16Array.of(0, 1, 2, 2, 1, 3).buffer) };
  assert.equal(bufferHash(indices, true, "unity"), "c33fba30");
  const unity = [bufferHash(places, true, "unity"), bufferHash(places, false, "unity")];
  assert.equal(new Set([...unity, "1b051020"]).size, 3);
  assert.equal(bufferHash({ ...places, holds: "blend" }, true, "unity"), unity[1]);
});

test("a model has the hashes of each of its meshes, under the names of an importer", async () => {
  const buffers = ["index", "position", "texcoord", "blend"].map((holds, i) => ({ holds, bytes: made(12, i) }));
  const items = await panel({ kind: "mesh", engine: "unity" }, { buffers: async () => [{ name: "Body", moved: true, buffers }] });
  assert.deepEqual(items.map(({ label, text }) => label ?? text), ["Body", "ib", "position", "texcoord", "blend"]);
});

test("a texture of Unreal Engine has one hash in either colour space, and one of Unity has two", () => {
  const level = { width: 64, height: 64, count: 7, bytes: made(4096, 1) };
  const hash = (engine, dxgi, change) => textureHash({ ...level, dxgi, ...change }, 0, engine);
  assert.equal(hash("unreal", 99), hash("unreal", 98));
  assert.notEqual(hash("unity", 99), hash("unity", 98));
  assert.equal(hash("unreal", 97), hash("unreal", 99));
  assert.equal(hash("unreal", 95), hash("unity", 95));
  assert.notEqual(hash("unreal", 99), hash("unreal", 99, { count: 1 }));
});

test("a dHash is that of the texture filters of XXMI", () => {
  const slope = picture(18, 16, (x, y) => [y < 8 ? 255 - (x >> 1) * 28 : (x >> 1) * 28, 0, 0, 255]);
  assert.equal(dhash(slope, false), "00000000ffffffff");
  const pairs = picture(18, 16, (x) => ((x >> 1) % 2 ? [128, 128, 0, 255] : [255, 0, 0, 128]));
  assert.deepEqual([dhash(pairs, true), dhash(pairs, false)], ["5555555555555555", "aaaaaaaaaaaaaaaa"]);
  assert.equal(dhash(picture(18, 16, () => [255, 136, 64, 255]), false), "ffff01ff000fffff");
});

test("a texture has a hash for each size that the game loads and is installed, and a dHash of the smallest that is large enough", async () => {
  const asked = [];
  const folio = {
    language: "en",
    level: async (n) => {
      const side = 1024 >> n;
      const bytes = n === 1 ? new Uint8Array(0) : made(16, n);
      return { width: side, height: side, count: 11, resident: 3, dxgi: 99, srgb: true, exact: true, bottomUp: false, bytes };
    },
    pixels: async (n) => (asked.push(n), picture(256, 256, (x) => [x, x, x, 255])),
  };
  const items = await panel({ kind: "texture", engine: "unreal" }, folio);
  const labels = items.filter(({ type }) => type === "value").map(({ label }) => label);
  assert.deepEqual([labels, asked], [["1024 × 1024", "256 × 256", "128 × 128", "256 × 256"], [2]]);
  // The game has other bytes than those that Folio turned into another form.
  const level = async (n) => ({ ...(await folio.level(n)), converted: true });
  const rest = await panel({ kind: "texture", engine: "unity" }, { ...folio, level });
  assert.deepEqual(rest.map(({ type }) => type), ["heading", "value"]);
});

test("a model with more hashes than a panel holds says so", async () => {
  const buffers = [{ holds: "index", bytes: made(12, 1) }];
  const meshes = Array(501).fill({ name: "Body", moved: true, buffers });
  const items = itemsOf(await panel({ kind: "mesh", engine: "unity" }, { language: "en", buffers: async () => meshes }));
  assert.deepEqual([items.length, items.at(-1).text], [1000, WORDS.en.more]);
});

test("the plugin speaks every language of Folio", () => {
  const languages = find("src/locales/*.json").map((path) => path.slice(12, -5)).sort();
  const { translations } = JSON.parse(read("plugins/hashes/plugin.json"));
  assert.deepEqual(["en", ...Object.keys(translations)].sort(), languages);
  assert.deepEqual(Object.keys(WORDS).sort(), languages);
  for (const [language, words] of Object.entries(WORDS)) {
    assert.deepEqual(Object.keys(words), Object.keys(WORDS.en), language);
    if (language !== "en") for (const name in words) assert.notEqual(words[name], WORDS.en[name], language);
  }
});
