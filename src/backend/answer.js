// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Asks Rust for something as the interface changes.

import { useEffect, useLayoutEffect, useReducer, useRef, useState } from "react";
import { readPreview, searchPaths } from "./backend";
import { Latest } from "./latest";

/**
 * Asks as `Latest` does whenever `key` changes, and forgets the answer with the `session` it belongs to.
 *
 * Returns the last `value` or `error`, and whether it is `ready`, so an answer to the present key, or still `pending`.
 */
function useAnswer(session, key, load, delay) {
  const [, redraw] = useReducer((n) => n + 1, 0);
  const latest = useRef(null);
  latest.current ??= new Latest(redraw);
  // Before the screen is painted, so that no game shows an answer from another.
  useLayoutEffect(() => () => latest.current.forget(), [session]);
  useEffect(() => latest.current.ask(key, load, delay), [key]);
  const { answer } = latest.current;
  const ready = key !== null && answer.key === key;
  return {
    value: answer.value,
    error: answer.error,
    ready,
    pending: key !== null && !ready,
    whenReady: (act) => latest.current.whenReady(act),
  };
}

const keyOf = (...parts) => JSON.stringify(parts);

/** Searches the open game for `request`, or for nothing if it is null. Typing waits `delay` ms for the next key press. */
export function useSearch(session, request, delay) {
  const key = request && keyOf(session, request.query, request.packages, request.offset, request.limit);
  return useAnswer(session, key, () => searchPaths(request), request?.query ? delay : 0);
}

/** Reads the file at `path` of the open game, or nothing if it is null. */
export function usePreview(session, path) {
  return useAnswer(session, path && keyOf(session, path), () => readPreview(path));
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
