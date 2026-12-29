// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The samples of an animation, which Rust gives a piece at a time.

/** How many samples are asked for at once. */
export const PIECE = 32;
/** How many pieces are loaded ahead of what shows. */
const AHEAD = 3;

/** The seconds that a motion of `{ rate, samples }` takes. Its last sample is its end. */
export const lengthOf = ({ rate, samples }) => (samples - 1) / rate;

/** Returns the numbers of the two samples around `seconds`, and how far it is from the one to the other. */
function around({ rate, samples }, seconds) {
  const at = Math.min(Math.max(seconds * rate, 0), samples - 1);
  const before = Math.floor(at);
  return { before, after: Math.min(before + 1, samples - 1), share: at - before };
}
const pieceOf = (sample) => Math.floor(sample / PIECE);

/**
 * Returns the numbers of the pieces to hold at `seconds`: the one that shows and those after it, from the start again, and the
 * first, which says what the `motion` is. Before that is there it is undefined, and the only one to hold.
 */
export function piecesAt(motion, seconds) {
  if (!motion) return [0];
  const count = Math.ceil(motion.samples / PIECE);
  const first = pieceOf(around(motion, seconds).before);
  return [...new Set([...Array.from({ length: AHEAD + 1 }, (_, i) => (first + i) % count), 0])];
}

/** Whether a piece that shows at `seconds` could not be loaded, for which `piece(n)` returns null. */
export function hasFailed(motion, seconds, piece) {
  if (!motion) return piece(0) === null;
  const { before, after } = around(motion, seconds);
  return [before, after].some((sample) => piece(pieceOf(sample)) === null);
}

/**
 * Returns the matrices of every bone at `seconds`, between two samples, or null if a piece is not there yet. `piece(n)`
 * returns the numbers of a piece.
 */
export function poseAt(motion, seconds, piece) {
  const { before, after, share } = around(motion, seconds);
  const sample = (n) => {
    const held = piece(pieceOf(n));
    if (!held) return null;
    const size = held.length / Math.min(PIECE, motion.samples - pieceOf(n) * PIECE);
    return held.subarray((n % PIECE) * size, ((n % PIECE) + 1) * size);
  };
  const [from, to] = [sample(before), sample(after)];
  if (!from || !to) return null;
  return from.map((value, i) => value + (to[i] - value) * share);
}
