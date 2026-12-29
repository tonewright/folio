// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { faultOf } from "../faults.js";

/**
 * Holds the answer to the latest of several questions, each named by a key. `changed` runs whenever `answer` does.
 *
 * `answer` is `{ key, value }`, or `{ key, error }` with the fault of a question that failed, and stays until the next one is answered.
 */
export class Latest {
  answer = { key: null };
  #changed;
  #asked = null;
  #again = null;
  #timer;
  #act = null;

  constructor(changed) {
    this.#changed = changed;
  }

  /**
   * Asks for `key` by calling `load` after `delay` milliseconds, and drops every earlier question. A null key only drops
   * them. An answer that is held already is not asked for again, but a failure is.
   */
  ask(key, load, delay = 0) {
    clearTimeout(this.#timer);
    this.#act = null;
    // Each question is an object of its own, so that a late answer to the same key is told from this one's.
    const asked = (this.#asked = { key });
    if (key === null || (this.answer.key === key && this.answer.error === undefined)) return;
    this.#again = () => this.ask(key, load);
    this.#timer = setTimeout(async () => {
      const result = await load().then(
        (value) => ({ value }),
        (error) => ({ error: faultOf(error) }),
      );
      if (this.#asked !== asked) return;
      this.answer = { key, ...result };
      const act = this.#act;
      this.#act = null;
      this.#changed();
      act?.(result.value);
    }, delay);
  }

  /** Calls `act` with the value once the present question is answered, which may be now, unless another is asked first. */
  whenReady(act) {
    if (this.answer.key === this.#asked?.key) act(this.answer.value);
    else this.#act = act;
  }

  /** Asks the present question again if it failed. */
  retry() {
    if (this.answer.error !== undefined && this.answer.key === this.#asked?.key) this.#again();
  }

  /** Drops the answer and the question. */
  forget() {
    this.ask(null);
    this.answer = { key: null };
    this.#changed();
  }
}
