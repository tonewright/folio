// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What can go wrong, each as a code with the sentence that a person reads. Those of Rust are in src-tauri/src/fault.rs.
//
// A sentence says why, and then what to do if there is something. What did not work is the title that stands above it, and
// the technical cause is among the details.

export const SENTENCES = {
  // Opening a game.
  "no-game": "Open a game first.",
  "game-running": "Quit the game before opening its files.",
  "game-unchecked": "Could not check whether the game is running.",
  "game-changed": "The game changed while it was opened. Open it again.",
  "no-folders": "Add the folder with the game’s files.",
  "folder-unread": "This folder could not be opened.",
  "no-unreal-files": "No .pak or .utoc files found.",
  "no-unity-files": "No files of a Unity game found.",
  "no-preset": "This engine preset is not supported. Choose another one.",
  "keys-unread": "This key file could not be read.",
  "keys-large": "The key file is larger than 1 MB.",
  "keys-empty": "The key file is empty.",
  "keys-lines": "This key file could not be read. Put one 64-digit key on each line.",
  "keys-json": "This key file has no usable keys. A .json file needs them in mainKey or dynamicKeys.",
  "keys-tables": "This key file could not be read. This game needs scramble tables in hexadecimal digits.",
  "mappings-kind": "The property mappings must be a .usmap file.",
  "mappings-unread": "This .usmap file could not be read.",
  "mappings-large": "The .usmap file is larger than 256 MB.",
  "layouts-unread": "The type layouts could not be read.",
  "layouts-large": "The type layouts are larger than 16 MB.",

  // Reading a file.
  "needs-mappings": "This game needs property mappings. Choose a .usmap file for this version.",
  "needs-layouts": "This game needs type layouts. Choose a file with them.",
  "needs-preset": "This engine preset does not fit the file. Choose another one.",
  "needs-key": "Your key file has no key that opens this file.",
  "needs-file": "This file needs another one that is not in the open archives.",
  "not-found": "This file is not in the open archives.",
  "file-unread": "This file could not be read.",
  "damaged-file": "This file is damaged or of an unknown version.",
  "unsupported-file": "This file’s format is not supported.",
  "large-file": "This file is too large to show whole.",
  "no-part": "This file has no such part.",
  "many-properties": "This file has too many properties to show.",
  "many-files": "Too many files to filter by kind.",
  "find-empty": "Type what to find.",
  "find-digits": "Use two hexadecimal digits a byte.",
  "not-a-table": "This file is not a table.",
  "not-a-material": "This file is not a material.",
  "not-a-picture": "This file is not a picture.",
  "damaged-picture": "This picture is damaged or not supported.",
  "not-a-texture": "This file is not a texture.",
  "empty-texture": "This texture is empty.",
  "texture-not-installed": "This texture is not installed.",
  "large-texture": "This texture is only installed in sizes over 4096 pixels.",
  "unsupported-texture": "This texture’s format is not supported.",
  "no-level": "This texture has no such level.",
  "not-a-model": "This file is not a model.",
  "model-not-installed": "This model is not installed.",
  "damaged-model": "This model is damaged.",
  "large-model": "This model is too large.",
  "no-bones": "This model has no bones to move.",
  "not-an-animation": "This file is not an animation.",
  "animation-not-installed": "This animation is not installed.",
  "long-animation": "This animation is too long.",
  "unfit-animation": "This animation moves none of this model’s bones.",
  "no-skeleton": "The skeleton of this animation is not in the open archives.",

  // Extracting.
  "extraction-runs": "Another extraction is still running.",
  "nothing-to-extract": "There is nothing to extract.",
  "no-target": "Choose a folder to extract to.",
  "target-in-game": "Choose a folder outside the game’s folders.",
  "no-space": "There is not enough free space on this disk.",
  "disk-full": "The disk is full.",
  "bad-name": "This file’s name does not work on Windows.",
  "file-unwritten": "This file could not be written.",
  "folder-gone": "This folder is no longer there.",

  // Plugins.
  "not-a-plugin": "This file is not a Folio plugin.",
  "plugin-names": "This plugin has a file with an unsupported name.",
  "large-plugin": "This plugin is too large.",
  "plugin-no-script": "This plugin has no main.js.",
  "plugin-manifest": "This plugin has a mistake in its plugin.json.",
  "plugin-newer": "This plugin needs a newer Folio.",
  "plugin-unread": "This plugin could not be read.",
  "plugin-gone": "This plugin is no longer there.",
  "plugin-folder": "This plugin’s folder must be named like its id.",
  "plugin-changed": "This plugin has changed. Turn it on again in Settings.",
  "plugin-file-changed": "This plugin file has changed. Add it again.",
  "plugins-unsaved": "The plugins folder could not be changed.",
  "plugins-opening": "Could not change how Windows opens plugins.",
  "plugin-failed": "The plugin failed.",
  "plugin-slow": "The plugin took too long.",

  // Folio itself.
  "no-log": "Folio could not write its log.",
  internal: "Something went wrong in Folio. Copy the details to report it.",
};

/** The faults that a person can mend in the settings of the game. */
const MENDED = new Set(["needs-mappings", "needs-layouts", "needs-preset", "needs-key"]);
export const isMended = ({ code }) => MENDED.has(code);

/** Returns an error of the fault `code`, with its technical `cause`. */
export const failure = (code, cause = null) => Object.assign(new Error(SENTENCES[code]), { code, cause });

/** Whether an error has a fault, as every one of Rust does. The `code` of the browser's own errors is another. */
export const isKnown = (error) => Object.hasOwn(SENTENCES, error?.code);

/** Returns the fault of whatever was thrown, as `{ code, cause }`. */
export function faultOf(error) {
  if (isKnown(error)) return { code: error.code, cause: error.cause ?? null };
  return { code: "internal", cause: String(error?.message ?? error) };
}

/** Returns a fault as text for a report, which is in English. `file` is the path of the game's file, if it is about one. */
export const detailsOf = ({ code, cause }, file, version) =>
  Object.entries({ Code: code, Cause: cause, File: file, Folio: version })
    .filter(([, value]) => value)
    .map(([name, value]) => name + ": " + value)
    .join("\n");
