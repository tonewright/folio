// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Finds the licence of everything that a built Folio contains, each as the path it is packed at and its bytes. It fails if one
// is missing.

import { execFileSync } from "node:child_process";
import { existsSync, globSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
import { build } from "vite";

const NAMED = /^((un)?licen[cs]e|copying|copyright|notices?)([-_.](?!(rs|js|mjs|ts|html|spdx)$).*)?$/i;

/**
 * The texts of what comes without its own, by the start of its name. They are from the repository of each, but that of selectors,
 * which has none there, is the MPL.
 */
const LACKING = new URL("licences/", import.meta.url);
function lacking(name) {
  const plain = name.replace("@", "").replace("/", "-");
  const texts = globSync("*.txt", { cwd: LACKING }).filter((text) => plain.startsWith(text.slice(0, -4)));
  if (!texts.length) throw new Error("No licence text for " + name);
  return readFileSync(new URL(texts.sort((a, b) => b.length - a.length)[0], LACKING));
}

const run = (program, ...words) => execFileSync(program, words, { encoding: "utf8", maxBuffer: 1 << 28 });
const cargo = (...words) => run("cargo", ...words, "--locked", "--manifest-path", "src-tauri/Cargo.toml");

/** Returns the paths of the licence texts in `folder`. */
const textsIn = (folder, ...patterns) =>
  globSync(patterns, { cwd: folder, withFileTypes: true, exclude: ({ name }) => name === "node_modules" || name === "target" })
    .filter((entry) => entry.isFile() && NAMED.test(entry.name))
    .map((entry) => join(entry.parentPath, entry.name));

/** Returns the folder of the repository that holds `folder`. */
const rootOf = (folder) => (existsSync(join(folder, ".git")) ? folder : rootOf(dirname(folder)));

/** Returns those of the crates in the program for this system. */
export function licencesOfCrates() {
  const [, host] = run("rustc", "-vV").match(/^host: (.+)$/m);
  const tree = cargo("tree", "-e", "normal", "--prefix", "none", "--target", host);
  const built = new Set(tree.split("\n").map((line) => line.split(" ").slice(0, 2).join(" ")));
  const files = new Map();
  /** Adds the `texts` in `folder` as those of `name`. */
  const add = (name, folder, texts) => {
    for (const text of texts) files.set(`${name}/${relative(folder, text).replaceAll("\\", "/")}`, readFileSync(text));
  };
  for (const { name, version, source, manifest_path } of JSON.parse(cargo("metadata", "--format-version", "1")).packages) {
    if (!built.has(`${name} v${version}`)) continue;
    const folder = dirname(manifest_path);
    // A crate that wraps a C library keeps the text of that one a folder down.
    const own = textsIn(folder, "*", "*/*");
    add(`${name}-${version}`, folder, own);
    // One of a repository with several is also under what stands at the top of that.
    const top = source?.startsWith("registry+") ? null : rootOf(folder);
    if (top) add(basename(source?.split(/[?#]/)[0] ?? top), top, textsIn(top, "*"));
    else if (!own.length) files.set(`${name}-${version}/LICENSE`, lacking(name));
  }
  return [...files];
}

/** Returns those of the packages in the interface. */
export async function licencesOfPackages() {
  const outDir = mkdtempSync(join(tmpdir(), "folio-licences-"));
  try {
    await build({ logLevel: "error", build: { outDir, emptyOutDir: true, license: { fileName: "licences.json" } } });
    const packages = JSON.parse(readFileSync(join(outDir, "licences.json"), "utf8"));
    return packages.map(({ name, version, text }) => {
      const held = text && !text.startsWith("SPDXVersion") ? Buffer.from(text) : lacking(name);
      return [`${name.replace("@", "").replace("/", "-")}-${version}/LICENSE`, held];
    });
  } finally {
    rmSync(outDir, { recursive: true });
  }
}

/** Returns that of Rust's own library. */
export function licenceOfRust() {
  const [version, name] = [run("rustc", "--version").split(" ")[1], "COPYRIGHT-library.html"];
  return [`rust-${version}/${name}`, readFileSync(join(run("rustc", "--print", "sysroot").trim(), "share/doc/rust", name))];
}
