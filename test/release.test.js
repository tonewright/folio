// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { notesOf } from "../tools/notes.mjs";
import { read } from "./sources.js";

const { version } = JSON.parse(read("package.json"));
const { GITHUB_REF_TYPE, GITHUB_REF_NAME } = process.env;

test("the interface, the program and its window have one version", () => {
  const crate = /^name = "folio"\nversion = "(.+)"$/m;
  const versions = ["package-lock.json", "src-tauri/tauri.conf.json"].map((path) => JSON.parse(read(path)).version);
  versions.push(...["src-tauri/Cargo.toml", "src-tauri/Cargo.lock"].map((path) => crate.exec(read(path))[1]));
  assert.deepEqual(new Set(versions), new Set([version]));
});

test("the notes have the changes of their version alone, each on a line of its own", () => {
  const notes = notesOf("# Changelog\n\n## 0.2.0\n\n2027-01-02\n\n- One that\n  goes on.\n  - Two.\n\n## 0.1.0\n\n- Old.\n", "0.2.0");
  assert.ok(notes.endsWith("## What is new\n\n2027-01-02\n\n- One that goes on.\n  - Two.\n"), notes);
  assert.throws(() => notesOf("## 0.2.0\n", "0.2"), /no part/);
});

test("a tag names the version, and the changelog has its date", { skip: GITHUB_REF_TYPE !== "tag" }, () => {
  assert.equal(GITHUB_REF_NAME, "v" + version);
  assert.match(notesOf(read("CHANGELOG.md"), version), /^\d{4}-\d{2}-\d{2}$/m);
});

test("every library that Folio takes from a folder beside it has a revision", () => {
  const taken = ["package.json", "src-tauri/Cargo.toml"].flatMap((path) => [...read(path).matchAll(/"(?:file:|\.\.\/)\.\.\/(\w+)/g)]);
  const wanted = JSON.parse(read("tools/libraries.json"));
  assert.deepEqual([...new Set(taken.map(([, name]) => name))].sort(), Object.keys(wanted).sort());
  for (const revision of Object.values(wanted)) assert.match(revision, /^[0-9a-f]{40}$/);
});
