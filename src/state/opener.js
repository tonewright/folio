// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { faultOf } from "../faults.js";

/**
 * Opens one game at a time, and of those asked for meanwhile only the last. `open` opens one, and `done` gets its
 * `{ report }` or `{ error }`, a fault, unless another was asked for. To ask for null closes the game, in its turn like any other.
 */
export function opener(open, done) {
  // The one asked for last, as `{ game }`, until it is its turn.
  let wanted = null;
  let opening = false;
  return async function ask(game) {
    wanted = { game };
    if (opening) return;
    opening = true;
    while (wanted) {
      const present = wanted.game;
      wanted = null;
      const result = await open(present).then(
        (report) => ({ report }),
        (error) => ({ error: faultOf(error) }),
      );
      if (!wanted) done(result);
    }
    opening = false;
  };
}
