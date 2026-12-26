// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Finds the project's own sources.

import { globSync, readFileSync } from "node:fs";

const root = new URL("../", import.meta.url);

export const read = (path) => readFileSync(new URL(path, root), "utf8");
export const find = (pattern) => globSync(pattern, { cwd: root }).map((path) => path.replaceAll("\\", "/"));
export const scripts = find("src/**/*.{js,jsx}");
