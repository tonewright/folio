// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Game profiles, as a person edits them.

/** Returns an empty profile. Its keys are the fields of `Profile` in src-tauri/src/profiles.rs. */
export const blankGame = (id) => ({
  id,
  name: "",
  folders: [],
  keyfile: "",
  mappings: "",
  engine: "stock",
  process: "",
});

/** Whether a profile says enough to be opened. */
export const isComplete = (game) => game.name.trim() !== "" && game.folders.length > 0;

/** Returns `games` with `game` in the place of the one with its id, or at the end. */
export const withGame = (games, game) =>
  games.some((other) => other.id === game.id)
    ? games.map((other) => (other.id === game.id ? game : other))
    : [...games, game];

/** Returns `games` with those `found` on this PC that it lacks. */
export const withFound = (games, found) => [
  ...games,
  ...found.filter((game) => !games.some((other) => other.id === game.id)),
];

export const withoutGame = (games, id) => games.filter((game) => game.id !== id);

/** Returns `folders` with `path` at `index`, or at the end, and no folder twice. */
export function withFolder(folders, path, index = folders.length) {
  const next = folders.slice();
  next[index] = path;
  return [...new Set(next)];
}
