// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

/**
 * Counts the time that a plugin itself takes, up to `most` milliseconds, and then calls `out`. It starts at once. While Folio
 * reads something for the plugin the clock rests, from the first `rest` to as many calls of `go`.
 */
export function clock(most, out, { now, after } = SYSTEM) {
  let [left, waits, since, cancel, ended] = [most, 0, 0, null, false];
  const start = () => {
    if (ended) return;
    since = now();
    cancel = after(left, out);
  };
  const stop = () => {
    cancel?.();
    cancel = null;
  };
  start();
  return {
    rest() {
      if (waits++) return;
      stop();
      left -= now() - since;
    },
    go() {
      if (!--waits) start();
    },
    stop() {
      ended = true;
      stop();
    },
  };
}

const SYSTEM = {
  now: () => performance.now(),
  after(ms, act) {
    const timer = setTimeout(act, ms);
    return () => clearTimeout(timer);
  },
};
