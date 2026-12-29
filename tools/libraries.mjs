// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Gets the libraries that Folio builds against into the folder beside it: `npm run libraries`. libraries.json names the revision
// of each that src-tauri/Cargo.lock was made with. One that is there already stays as it is.

import { execFileSync, execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const beside = fileURLToPath(new URL("../../", import.meta.url));
const wanted = JSON.parse(readFileSync(new URL("libraries.json", import.meta.url), "utf8"));
/** Those of the interface, which uses what they build. */
const BUILT = ["lumen", "scena"];

/** Returns where each library is, by its name. */
export const libraries = Object.fromEntries(Object.keys(wanted).map((name) => [name, beside + name]));

/** Runs Git in `folder` and returns what it prints. */
export const git = (folder, ...words) => execFileSync("git", ["-C", folder, ...words], { encoding: "utf8" }).trim();

if (process.argv[1] === import.meta.filename)
  for (const [name, revision] of Object.entries(wanted)) {
    const folder = libraries[name];
    if (existsSync(folder)) {
      const held = git(folder, "rev-parse", "HEAD");
      console.log(name, held === revision ? "is there" : `stays at ${held}, and Folio was tested with ${revision}`);
      continue;
    }
    execFileSync("git", ["clone", "--quiet", "https://github.com/tonewright/" + name, folder], { stdio: "inherit" });
    git(folder, "checkout", "--quiet", "--detach", revision);
    // A shell finds npm, which is a script on Windows.
    if (BUILT.includes(name)) execSync("npm ci --ignore-scripts --no-audit --no-fund && npm run build", { cwd: folder, stdio: "inherit" });
    console.log(name, "is new");
  }
