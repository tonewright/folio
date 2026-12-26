// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Asks Rust for something as the interface changes. Every hook forgets what it holds with the `session` it belongs to.

import { useEffect, useLayoutEffect, useReducer, useRef, useState } from "react";
import { Latest } from "./latest";
import { Supply } from "./supply";

/** How many things a page holds. */
const PAGE = 100;

export const keyOf = (...parts) => JSON.stringify(parts);

/**
 * Returns the one object that `make` returns, which can redraw the component and is told to `forget`. What failed is tried
 * again when the person returns to the window, as they may have quit the game that held its files.
 */
function useHeld(session, make) {
  const [, redraw] = useReducer((n) => n + 1, 0);
  const held = useRef(null);
  held.current ??= make(redraw);
  // Before the screen is painted, so that no game shows an answer from another.
  useLayoutEffect(() => () => held.current.forget(), [session]);
  useEffect(() => {
    const retry = () => held.current.retry();
    window.addEventListener("focus", retry);
    return () => window.removeEventListener("focus", retry);
  }, []);
  return held.current;
}

/**
 * Asks as `Latest` does whenever `key` changes. A null key asks nothing.
 *
 * Returns the last `value` or `error`, and whether it is `ready`, so an answer to the present key, or still `pending`.
 */
export function useAnswer(session, key, load, delay) {
  const latest = useHeld(session, (redraw) => new Latest(redraw));
  useEffect(() => latest.ask(key, load, delay), [session, key]);
  const { answer } = latest;
  const ready = key !== null && answer.key === key;
  return {
    value: answer.value,
    error: answer.error,
    ready,
    pending: key !== null && !ready,
    whenReady: (act) => latest.whenReady(act),
  };
}

/** Returns a `Supply` made with `options`. */
export const useSupply = (session, options) => useHeld(session, (redraw) => new Supply(redraw, options));

/**
 * A long list that is loaded a page at a time. `load(offset, limit)` returns `{ count, items }`.
 *
 * The first page is asked for as `useAnswer` does, so the last list stays until the next one is there. `item(i)` is undefined
 * until it arrives, which it does once `see(first, last)` has named it.
 */
export function usePages(session, key, load, delay) {
  const first = useAnswer(session, key, async () => ({ ...(await load(0, PAGE)), key, load }), delay);
  const rest = useSupply(session, { keep: 40 });
  const [range, setRange] = useState([0, 0]);
  const list = first.value;
  const nameOf = (page) => page + " " + list.key;
  useEffect(() => {
    if (!list) return;
    const pages = [];
    for (let page = Math.max(1, Math.floor(range[0] / PAGE)); page * PAGE <= range[1]; page++)
      if (page * PAGE < list.count) pages.push(nameOf(page));
    rest.want(pages, async ([name]) => [(await list.load(parseInt(name) * PAGE, PAGE)).items]);
  }, [list, range]);
  return {
    ...first,
    /** The key that the list held now was asked for with. */
    key: list?.key ?? null,
    count: list?.count ?? 0,
    item(i) {
      const page = Math.floor(i / PAGE);
      return (page ? rest.get(nameOf(page)) : list?.items)?.[i % PAGE];
    },
    /** Returns the number of the first item that has arrived and that `test` holds for, or -1. */
    find(test) {
      for (let page = 0; list && page * PAGE < list.count; page++) {
        const at = ((page ? rest.get(nameOf(page)) : list.items) ?? []).findIndex(test);
        if (at >= 0) return page * PAGE + at;
      }
      return -1;
    },
    see: (from, to) => setRange((old) => (old[0] === from && old[1] === to ? old : [from, to])),
  };
}

/** Whether `on` has stood for `delay` milliseconds. */
export function useDelayed(on, delay) {
  const [late, setLate] = useState(false);
  useEffect(() => {
    if (!on) return;
    const timer = setTimeout(() => setLate(true), delay);
    return () => {
      clearTimeout(timer);
      setLate(false);
    };
  }, [on, delay]);
  return on && late;
}
