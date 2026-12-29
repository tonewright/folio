// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Which rows of a long list show. A browser cannot scroll a page of any height, so a longer list is scrolled faster.

/** The tallest that a list is made, in pixels. */
const TALLEST = 8_000_000;

/** Returns how tall a list is made, and how many pixels of it each pixel scrolled passes. */
function scaled({ view, count, height }) {
  const whole = count * height;
  const total = Math.min(whole, TALLEST);
  return { total, speed: total > view ? (whole - view) / (total - view) : 1 };
}

/**
 * Returns what to draw of `count` rows, each `height` pixels tall, in a view `view` pixels tall that is scrolled to `top`:
 * the rows from `first` up to `last`, at `offset` pixels from the top of a list `total` pixels tall.
 */
export function shownRows(list, more = 0) {
  const { total, speed } = scaled(list);
  const { top, view, count, height } = list;
  const at = Math.min(top * speed, Math.max(0, count * height - view));
  const first = Math.max(0, Math.floor(at / height) - more);
  const last = Math.min(count, Math.ceil((at + view) / height) + more);
  return { total, speed, first, last, offset: Math.max(0, top + first * height - at) };
}

/**
 * Returns where to scroll to so that what stood at the top of the list `from` stays there in the list `to`, whose rows have
 * another height or hold more or fewer things. `per` is how many things a row holds.
 */
export function keptAt(from, to) {
  const thing = ((from.top * scaled(from).speed) / from.height) * from.per;
  return ((thing / to.per) * to.height) / scaled(to).speed;
}

/** Returns where to scroll to so that row `i` shows, moving no more than needed. */
export function scrolledTo(list, i) {
  const { speed } = scaled(list);
  const { top, view, height } = list;
  const [start, end] = [i * height, (i + 1) * height];
  const at = top * speed;
  if (start < at) return start / speed;
  return end > at + view ? (end - view) / speed : top;
}
