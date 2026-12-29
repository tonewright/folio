// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Holds which part of Folio may use which. docs/ARCHITECTURE.md says what each is for.

import test from "node:test";
import assert from "node:assert/strict";
import { posix } from "node:path";
import { find, read, scripts } from "./sources.js";

// Each part may use those of the lines below its own.
const INTERFACE = [
  ["main"],
  ["app"],
  ["browse", "palette", "settings"],
  ["viewer", "extract"],
  ["files"],
  ["parts"],
  ["state"],
  ["backend"],
  ["i18n", "icons", "paths"],
  ["plural", "storage"],
];
const RUST = [
  ["main"],
  ["commands"],
  ["extract", "views"],
  ["assets"],
  ["library"],
  ["catalogue", "keys", "process", "profiles"],
  ["engine", "input", "kind"],
  ["advice", "hands", "kept", "names", "packet"],
  ["lock"],
];

/** Fails for a part that uses another beside or above it. `uses` are `[file, part, usedPart]`. */
function holds(layers, uses) {
  const depthOf = (part) => {
    const depth = layers.findIndex((layer) => layer.includes(part));
    assert.ok(depth >= 0, part + " has no layer");
    return depth;
  };
  for (const [file, part, used] of uses)
    assert.ok(part === used || depthOf(part) < depthOf(used), `${file} uses ${used}, which is not below ${part}`);
}

/** The part that a file belongs to: its folder below `root`, or its own name. */
const partOf = (path, root) => path.slice(root.length).split("/")[0].replace(/\.\w+$/, "");

test("each part of the interface uses only what lies below it", () => {
  const uses = scripts.flatMap((path) => {
    const named = [...read(path).matchAll(/from "(\.[^"]+)"/g)].map(([, name]) => posix.join(posix.dirname(path), name));
    return named.map((used) => [path, partOf(path, "src/"), partOf(used, "src/")]);
  });
  assert.ok(uses.length > 100);
  holds(INTERFACE, uses);
});

test("each module of Rust uses only what lies below it", () => {
  const root = "src-tauri/src/";
  const uses = find(root + "**/*.rs")
    .filter((path) => partOf(path, root) !== "tests" && !path.endsWith("/tests.rs"))
    .flatMap((path) => {
      const code = read(path).split("#[cfg(test)]\nmod tests")[0].replace(/^\s*\/\/.*$/gm, "");
      const several = [...code.matchAll(/use crate::\{([^}]+)\}/g)].flatMap(([, names]) => names.match(/\w+/g));
      const single = [...code.matchAll(/crate::(\w+)/g)].map(([, name]) => name);
      return [...single, ...several].map((used) => [path, partOf(path, root), used]);
    });
  assert.ok(uses.length > 50);
  holds(RUST, uses);
});
