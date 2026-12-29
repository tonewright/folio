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

/**
 * Returns `games` with every folder of those `found` on this PC, where a profile has the `Paks` folder alone. Folio once
 * found no other, though a game can keep archives beside it.
 */
export const withFolders = (games, found) =>
  games.map((game) => {
    const folders = found.find((other) => other.id === game.id)?.folders;
    return folders && game.folders.join() === folders[0] + "\\Paks" ? { ...game, folders } : game;
  });

export const withoutGame = (games, id) => games.filter((game) => game.id !== id);

/** Returns the fields that change in `game` for another preset. The files that one engine needs say nothing to another. */
export function withPreset(game, id, presets) {
  const engineOf = (id) => presets.find((preset) => preset.id === id)?.engine;
  return engineOf(id) === engineOf(game.engine) ? { engine: id } : { engine: id, keyfile: "", mappings: "" };
}

/** Returns `folders` with `path` at `index`, or at the end, and no folder twice. */
export function withFolder(folders, path, index = folders.length) {
  const next = folders.slice();
  next[index] = path;
  return [...new Set(next)];
}
