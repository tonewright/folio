// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Helpers for the paths of mounted files, which always use forward slashes.

// `matches` is also in src-tauri/src/catalogue/query.rs. test/paths.json holds both sides to the same answers.

/** The last part of a path. */
export const fileName = (path) => path.slice(path.lastIndexOf("/") + 1);

/** The extension of a path in lower case, without its dot. */
export const extensionOf = (path) => /\.([^./]*)$/.exec(path)?.[1].toLowerCase() ?? "";

/** The folder of a path, with its trailing slash. */
export const folderName = (path) => path.slice(0, path.lastIndexOf("/") + 1);

/** The last part of an engine's name for a package, or for an object in it, which mostly has the package's own name. */
export const shortName = (name) => fileName(name).replace(/^([^.]+)\.\1$/, "$1");

/** The file name without its extension. */
export const stemOf = (path) => fileName(path).replace(/(?<=.)\.[^.]*$/, "");

/** The file name as a title: an asset of Unreal Engine without its extension. That of Unity's says what an asset is. */
export const assetName = (path) => fileName(path).replace(/\.uasset$/i, "");

/** Whether `text` holds every word of `query`, in any order and either case. A backslash counts as a slash. */
export function matches(text, query) {
  const lower = text.toLowerCase();
  return query
    .replaceAll("\\", "/")
    .toLowerCase()
    .trim()
    .split(/\s+/)
    .every((word) => lower.includes(word));
}

/** Returns the path of `name` in `folder` on the disk, with the slash that the folder has. */
export const joined = (folder, name) => folder + (folder.includes("\\") ? "\\" : "/") + name;

/** Returns the file that a link from Rust leads to, as the game sees it, or null if nothing holds it. */
export const linkedFile = (link) => (link?.path ? { path: link.path, archive: null } : null);
