// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Finds the project's own sources.

import { globSync, readFileSync } from "node:fs";

const root = new URL("../", import.meta.url);

export const read = (path) => readFileSync(new URL(path, root), "utf8");
export const find = (pattern) => globSync(pattern, { cwd: root }).map((path) => path.replaceAll("\\", "/"));
export const scripts = find("src/**/*.{js,jsx}");

/** Rust's sources without their comments and tests. */
export const rust = find("src-tauri/src/**/*.rs")
  .filter((path) => !/(^|\/)tests(\/|\.rs$)/.test(path))
  .map((path) => read(path).split("#[cfg(test)]\nmod tests {")[0].replace(/^\s*\/\/.*$/gm, ""))
  .join("\n");
