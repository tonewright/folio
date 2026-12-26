// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { placeOf, runsOf } from "../src/viewer/views/hex.js";
import { findIn, linesOf, marksOf, piecesOf } from "../src/viewer/views/lines.js";
import { cornersOf } from "../src/viewer/views/wire.js";

test("a text is cut at every kind of line end, and a very long line into pieces", () => {
  assert.deepEqual(
    linesOf("a\r\nb\n\rc").map(({ number, text }) => [number, text]),
    [
      [1, "a"],
      [2, "b"],
      [3, ""],
      [4, "c"],
    ],
  );
  const long = linesOf("x".repeat(2500) + "\ny");
  assert.deepEqual(
    long.map(({ number, text }) => [number, text.length]),
    [
      [1, 1000],
      [undefined, 1000],
      [undefined, 500],
      [2, 1],
    ],
  );
});

test("words are found in either case, up to a limit", () => {
  const lines = linesOf("Jade jade\nnone\nJADE");
  assert.deepEqual(findIn(lines, "jade"), [
    { line: 0, at: 0 },
    { line: 0, at: 5 },
    { line: 2, at: 0 },
  ]);
  assert.equal(findIn(lines, "jade", 2).length, 2);
  assert.deepEqual(findIn(lines, ""), []);
});

test("a match across the pieces of a long line is found once, and marked in both", () => {
  const found = findIn(linesOf("ab\n" + "-".repeat(997) + "needle needle"), "NEEDLE");
  assert.deepEqual(found, [
    { line: 1, at: 997 },
    { line: 2, at: 4 },
  ]);
  assert.deepEqual(
    [...marksOf(found, 6)],
    [
      [1, [{ from: 997, to: 1000, match: 0 }]],
      [
        2,
        [
          { from: 0, to: 3, match: 0 },
          { from: 4, to: 10, match: 1 },
        ],
      ],
    ],
  );
});

test("the pieces of a line make up the line, and tell a key from a value", () => {
  const json = '  "a\\"b": [1.5e3, true, "c: 2"],';
  const pieces = piecesOf(json, "json");
  assert.equal(pieces.map(([, text]) => text).join(""), json);
  assert.deepEqual(
    pieces.filter(([sort]) => sort),
    [
      ["key", '"a\\"b"'],
      ["number", "1.5e3"],
      ["number", "true"],
      ["text", '"c: 2"'],
    ],
  );
  assert.deepEqual(piecesOf("A=b=c", "ini"), [
    ["key", "A"],
    ["", "="],
    ["text", "b=c"],
  ]);
  assert.deepEqual([piecesOf("[S]", "ini")[0][0], piecesOf("; x", "ini")[0][0]], ["section", "note"]);
  assert.deepEqual(piecesOf("A=b", "txt"), [["", "A=b"]]);
});

test("bytes are shown in runs of a like sort, with a match apart", () => {
  assert.deepEqual(runsOf([0, 0, 0x41, 0x42, 200]), [
    { hex: "00 00 ", text: "..", sort: "zero" },
    { hex: "41 42 ", text: "AB", sort: "text" },
    { hex: "c8 ", text: ".", sort: "" },
  ]);
  // A match that began on the line before ends on this one.
  const sorts = runsOf([0x41, 0x42, 0x43], 16, [14, 3]).map(({ text, sort }) => [text, sort]);
  assert.deepEqual(sorts, [
    ["A", "found"],
    ["BC", "text"],
  ]);
  assert.equal(placeOf(0x1f0), "000001f0");
});

test("a wireframe gives each corner of a triangle a vertex and a colour of its own", () => {
  const mesh = cornersOf({
    positions: Float32Array.of(0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0),
    indices: Uint32Array.of(0, 1, 2, 2, 1, 3),
  });
  assert.deepEqual([...mesh.positions.slice(9)], [0, 1, 0, 1, 0, 0, 1, 1, 0]);
  assert.deepEqual([...mesh.indices], [0, 1, 2, 3, 4, 5]);
  assert.deepEqual([...mesh.colours.slice(12)], [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255]);
});
