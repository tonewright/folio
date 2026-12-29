// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What a person can choose for a game of each engine, by the `engine` of the presets in src-tauri/src/engine/presets.rs.

/**
 * `folders` says which folders to add. `keyfile` and `mappings` are the fields of a profile that hold a file, each with its
 * name, what it is for and the extensions it can have.
 */
export const ENGINES = {
  unreal: {
    folders: {
      hint: "Add folders with .pak or .utoc files. The folders inside them are read too. Later folders take priority.",
    },
    keyfile: {
      label: "AES key file",
      hint: "A .json key list, or one hex key per line.",
      extensions: ["json", "txt", "keys"],
    },
    mappings: {
      label: "Property mappings",
      hint: "A .usmap file for this version of the game. Most Unreal Engine 5 games need one.",
      extensions: ["usmap"],
    },
  },
  unity: {
    folders: {
      hint: "Add the folder whose name ends in _Data. The folders inside it are read too. Later folders take priority.",
    },
    keyfile: {
      label: "Key file",
      hint: "Only for a game that scrambles its archives: a .txt file with its scramble tables in hex.",
      extensions: ["txt"],
    },
    mappings: {
      label: "Type layouts",
      hint: "Only for a game that leaves them out: a .txt file with the fields of each type.",
      extensions: ["txt"],
    },
  },
};
