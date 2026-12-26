// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Helpers for the paths of mounted files, which always use forward slashes.

// `isPackage` and `matches` are also in src-tauri/src/search.rs. test/paths.json holds both sides to the same answers.

/** Whether a path is a package, by its extension. */
export const isPackage = (path) => /\.(uasset|umap)$/i.test(path);

/** The last part of a path. */
export const fileName = (path) => path.slice(path.lastIndexOf("/") + 1);

/** The folder of a path, with its trailing slash. */
export const folderName = (path) => path.slice(0, path.lastIndexOf("/") + 1);

/** The file name as a title: an asset without its extension. */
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
