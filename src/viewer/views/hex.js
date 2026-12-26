// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

/** How many bytes a line of the hex view shows. */
export const WIDTH = 16;

const isReadable = (byte) => byte > 0x1f && byte < 0x7f;

/**
 * Returns a line as runs of like bytes, `{ hex, text, sort }`. `sort` is "text" for readable bytes, "zero" for zeros, "" for
 * others, and "found" for those from `found[0]` that are `found[1]` long. `offset` is where the line starts.
 */
export function runsOf(bytes, offset = 0, found = null) {
  const runs = [];
  bytes.forEach((byte, i) => {
    const at = offset + i;
    const isFound = found && at >= found[0] && at < found[0] + found[1];
    const sort = isFound ? "found" : isReadable(byte) ? "text" : byte ? "" : "zero";
    if (runs.at(-1)?.sort !== sort) runs.push({ hex: "", text: "", sort });
    const run = runs.at(-1);
    run.hex += byte.toString(16).padStart(2, "0") + (i === WIDTH / 2 - 1 ? "  " : " ");
    run.text += isReadable(byte) ? String.fromCharCode(byte) : ".";
  });
  return runs;
}

/** Returns the place of a line as eight digits or more. */
export const placeOf = (offset) => offset.toString(16).padStart(8, "0");
