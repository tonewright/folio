// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { faultOf } from "../faults.js";

/**
 * Holds many pieces of something, each named by a key, and loads those that are wanted. `changed` runs whenever a piece
 * arrives.
 *
 * It loads `batch` pieces at a time, and holds `keep` of them, or as many as are wanted. A piece whose loading failed is null,
 * and is not asked for again until `retry`. `error` is the fault of the last one, or null.
 */
export class Supply {
  error = null;
  #changed;
  #batch;
  #keep;
  #held = new Map();
  #failed = new Set();
  #wanted = [];
  #load;
  #loading = false;
  #turn = 0;

  constructor(changed, { batch = 1, keep = 400 } = {}) {
    this.#changed = changed;
    this.#batch = batch;
    this.#keep = keep;
  }

  /** Returns a piece, null if it could not be loaded, or undefined until it arrives. */
  get(key) {
    return this.#failed.has(key) ? null : this.#held.get(key);
  }

  /** Asks for the pieces `keys` in place of any asked for before. `load` takes some of the keys and returns a value each. */
  want(keys, load) {
    this.#wanted = keys;
    this.#load = load;
    if (!this.#loading) this.#run();
  }

  async #run() {
    this.#loading = true;
    for (;;) {
      const keys = this.#wanted.filter((key) => this.get(key) === undefined).slice(0, this.#batch);
      if (!keys.length) break;
      const turn = this.#turn;
      const { values, error } = await this.#load(keys).then(
        (values) => ({ values }),
        (error) => ({ error: faultOf(error) }),
      );
      if (turn !== this.#turn) continue;
      if (values) keys.forEach((key, i) => this.#held.set(key, values[i] ?? null));
      else {
        keys.forEach((key) => this.#failed.add(key));
        this.error = error;
      }
      this.#trim();
      this.#changed();
    }
    this.#loading = false;
  }

  #trim() {
    if (this.#held.size <= this.#keep) return;
    const wanted = new Set(this.#wanted);
    for (const key of this.#held.keys()) {
      if (this.#held.size <= this.#keep) return;
      if (!wanted.has(key)) this.#held.delete(key);
    }
  }

  /** Asks again for the pieces that failed, of those that are wanted. */
  retry() {
    if (!this.#failed.size) return;
    this.#failed.clear();
    this.error = null;
    this.#changed();
    if (!this.#loading) this.#run();
  }

  /** Drops every piece, and whatever is on its way. */
  forget() {
    this.#turn += 1;
    this.#held.clear();
    this.#failed.clear();
    this.error = null;
    this.#wanted = [];
    this.#changed();
  }
}
