// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useAnswer } from "../backend/answer";
import { measurePicks } from "../backend/backend";

const numbers = new WeakMap();
let next = 0;

/** Returns a number for a list, which takes no time however long the list is. */
function numberOf(list) {
  if (!numbers.has(list)) numbers.set(list, next++);
  return numbers.get(list);
}

/**
 * Asks how much `entries` are. `total` is `{ files, bytes }` and `of(entry)` the same for one, or undefined until they are
 * known. The last ones stay until the next are there. It asks after `delay` milliseconds, unless the entries change.
 */
export function useAmounts(session, entries, delay) {
  const load = async () => {
    const { total, picks } = await measurePicks(entries.map((entry) => entry.pick));
    return { total, each: new Map(entries.map((entry, i) => [entry.key, picks[i]])) };
  };
  const { value, error } = useAnswer(session, entries.length ? numberOf(entries) : null, load, delay);
  return { total: value?.total, of: (entry) => value?.each.get(entry.key), error };
}
