// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { hasFailed, lengthOf, PIECE, piecesAt, poseAt } from "../src/viewer/motion.js";

/** An animation of `samples` with one number each, which is its place. */
const counting = (samples) => ({
  motion: { rate: 10, samples },
  piece: (n) => Float32Array.from({ length: Math.min(PIECE, samples - n * PIECE) }, (_, i) => n * PIECE + i),
});

test("a pose lies between the two samples around it, also where one piece ends", () => {
  const { motion, piece } = counting(PIECE + 3);
  const at = (seconds) => poseAt(motion, seconds, piece)[0];
  assert.deepEqual([0, 0.25, (PIECE - 0.5) / 10, lengthOf(motion), 99].map((s) => +at(s).toFixed(4)), [0, 2.5, PIECE - 0.5, PIECE + 2, PIECE + 2]);
});

test("there is no pose until its piece is there", () => {
  const { motion, piece } = counting(PIECE + 3);
  const first = (n) => (n === 0 ? piece(0) : undefined);
  assert.equal(poseAt(motion, (PIECE - 0.5) / 10, first), null);
  assert.ok(poseAt(motion, 1, first));
});

test("a piece that failed is told of from the last sample before it on", () => {
  const { motion, piece } = counting(PIECE * 3);
  const second = (n) => (n === 1 ? null : piece(n));
  const at = (sample) => hasFailed(motion, sample / 10, second);
  assert.deepEqual([PIECE - 2, PIECE - 1, PIECE, PIECE * 2].map(at), [false, true, true, false]);
  assert.deepEqual([null, undefined].map((held) => hasFailed(undefined, 0, () => held)), [true, false]);
});

test("the first piece and those ahead are held, from the start again at the end, and each once", () => {
  const long = { rate: 10, samples: PIECE * 9 };
  assert.deepEqual(piecesAt(long, 0), [0, 1, 2, 3]);
  assert.deepEqual(piecesAt(long, (PIECE * 4) / 10), [4, 5, 6, 7, 0]);
  assert.deepEqual(piecesAt(long, (PIECE * 7) / 10), [7, 8, 0, 1]);
  assert.deepEqual(piecesAt(undefined, 0), [0]);
  assert.deepEqual(piecesAt({ rate: 10, samples: 2 }, 0), [0]);
});
