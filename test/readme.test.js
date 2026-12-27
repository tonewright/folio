// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Holds the README, its translations and the other docs to each other, to the interface and to the files they name.

import test from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { posix } from "node:path";
import { find, read } from "./sources.js";

const ids = find("src/locales/*.json").map((path) => posix.basename(path, ".json"));
const wordsOf = (id) => JSON.parse(read(`src/locales/${id}.json`));
const fileOf = (id) => (id === "en" ? "README.md" : `docs/readme/${id}.md`);
const all = (text, pattern) => [...text.matchAll(pattern)].map((found) => found[1]);
const boldOf = (id) => all(read(fileOf(id)), /\*\*([^*]+)\*\*/g);

test("the README is there in every language, and names each of them", () => {
  for (const id of ids)
    for (const other of ids) {
      const name = all(read("src/i18n.js"), new RegExp(`^  "?${other}"?: "(.+)",$`, "gm"))[0];
      assert.ok(read(fileOf(id)).includes(name), `${fileOf(id)} does not name ${name}`);
    }
});

test("a word in bold is one of the interface in the language of the text, or a key", () => {
  const english = wordsOf("en");
  const keys = boldOf("en").filter((word) => !Object.hasOwn(english, word));
  for (const key of keys) assert.match(key, /^((Ctrl|Alt)\+)?([A-Z←→↑↓]|Enter|Escape|Shift|Ctrl)$/);
  const wanted = boldOf("en");
  for (const id of ids) {
    const words = wordsOf(id);
    assert.deepEqual(boldOf(id).sort(), wanted.map((word) => words[word] ?? word).sort(), fileOf(id));
  }
});

test("every translation has the parts of the README", () => {
  const partsOf = (id) => {
    const text = read(fileOf(id));
    const count = (pattern) => all(text, pattern).length;
    const links = all(text, /https?:([^\s)"]+)/g).sort();
    return { headings: count(/^(#+) /gm), rows: count(/^(\|)/gm), steps: count(/^(\d)\. /gm), points: count(/^(-) /gm), code: all(text, /`([^`]+)`/g).sort(), links };
  };
  for (const id of ids) assert.deepEqual(partsOf(id), partsOf("en"), fileOf(id));
});

/** Returns the address that GitHub gives a heading. */
const anchorOf = (heading) =>
  heading
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\p{M} _-]/gu, "")
    .replaceAll(" ", "-");

test("every link to a file or a heading leads somewhere, and every picture is shown", () => {
  const root = new URL("../", import.meta.url);
  const shown = new Set();
  for (const path of [...find("*.md"), ...find("docs/**/*.md")]) {
    const text = read(path);
    for (const link of [...all(text, /\]\(([^)\s]+)\)/g), ...all(text, /(?:href|src)="([^"]+)"/g)]) {
      if (/^https?:/.test(link)) continue;
      const [file, anchor] = link.split("#");
      const target = file ? posix.join(posix.dirname(path), file) : path;
      assert.ok(existsSync(new URL(target, root)), `${path} links to ${link}`);
      if (anchor) assert.ok(all(read(target), /^#+ (.+)$/gm).map(anchorOf).includes(anchor), `${path} links to ${link}`);
      shown.add(target);
    }
  }
  for (const picture of find("docs/images/**/*.webp")) assert.ok(shown.has(picture), picture + " is not shown");
});
