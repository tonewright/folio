// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What a plugin may return from `panel`. It comes from a program that Folio does not trust, so what is not right is refused
// here, and nothing but the fields named here goes on to the panel.

const ITEMS = 1_000;
const COLUMNS = 8;
/** What all tables and all pictures of a panel may hold together. Each is drawn at once, and no clock stops that. */
const CELLS = 8_000;
const PIXELS = 4 << 20;
const LETTERS = 2_000;
const SIDE = 1_024;

function text(value, name) {
  if (typeof value === "number") return String(value);
  if (typeof value !== "string") throw new Error(`${name} must be a text or a number`);
  return value.length > LETTERS ? value.slice(0, LETTERS) + "\u2026" : value;
}
function list(value, name, most) {
  if (!Array.isArray(value)) throw new Error(`${name} must be a list`);
  if (value.length > most) throw new Error(`${name} must hold at most ${most}`);
  return value;
}
const path = (value) => (value === undefined || value === null ? null : text(value, "path"));

const TYPES = {
  heading: (item) => ({ text: text(item.text, "text") }),
  text: (item) => ({ text: text(item.text, "text") }),
  value: (item) => ({ label: text(item.label, "label"), value: text(item.value, "value"), path: path(item.path) }),
  table(item) {
    const columns = list(item.columns, "columns", COLUMNS).map((column) => text(column, "a column"));
    const rows = list(item.rows, "rows", CELLS).map((row) => list(row, "a row", COLUMNS).map((cell) => text(cell, "a cell")));
    return { columns, rows };
  },
  picture(item) {
    const { width, height, rgba } = item;
    const isSide = (side) => Number.isInteger(side) && side > 0 && side <= SIDE;
    if (!isSide(width) || !isSide(height)) throw new Error(`width and height must be whole numbers up to ${SIDE}`);
    if (!ArrayBuffer.isView(rgba) || rgba.byteLength !== width * height * 4) throw new Error("rgba must hold four bytes a pixel");
    return { width, height, bytes: new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.byteLength), label: text(item.label, "label") };
  },
};

/** Returns the items to draw, or fails with what is wrong with them, for the plugin's author. */
export function itemsOf(returned) {
  let [cells, pixels] = [0, 0];
  return list(returned, "What panel returns", ITEMS).map((item, i) => {
    const type = Object.hasOwn(TYPES, item?.type) ? item.type : null;
    if (!type) throw new Error(`Item ${i + 1} has no type that Folio knows`);
    try {
      const made = { type, ...TYPES[type](item) };
      if (type === "table") cells += made.rows.reduce((sum, row) => sum + Math.max(row.length, 1), 0);
      if (type === "picture") pixels += made.width * made.height;
      if (cells > CELLS) throw new Error(`the tables of a panel must hold at most ${CELLS} cells`);
      if (pixels > PIXELS) throw new Error(`the pictures of a panel must hold at most ${PIXELS} pixels`);
      return made;
    } catch (error) {
      throw new Error(`Item ${i + 1}: ${error.message}`);
    }
  });
}
