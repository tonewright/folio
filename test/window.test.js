// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { keptAt, scrolledTo, shownRows } from "../src/parts/window.js";

const list = { top: 0, view: 100, count: 1000, height: 20 };

test("the rows that show are drawn where they belong, with some more around them", () => {
  assert.deepEqual(shownRows({ ...list, top: 50 }), { total: 20000, speed: 1, first: 2, last: 8, offset: 40 });
  const { first, last, offset } = shownRows({ ...list, top: 50 }, 5);
  assert.deepEqual([first, last, offset], [0, 13, 0]);
  assert.equal(shownRows({ ...list, count: 3 }).last, 3);
  assert.equal(shownRows({ ...list, top: 90000 }).last, 1000);
});

test("a list too tall for a browser still reaches its last row", () => {
  const long = { ...list, count: 100_000_000 };
  const { total } = shownRows(long);
  assert.ok(total < 10_000_000);
  const end = shownRows({ ...long, top: total - long.view });
  assert.equal(end.last, long.count);
  // The last row ends where the list does.
  assert.ok(Math.abs(end.offset + (end.last - end.first) * long.height - total) < 1);
});

test("what stands at the top of a list stays there when its rows change", () => {
  const from = { ...list, per: 6, top: 200 };
  assert.equal(keptAt(from, { ...from, per: 4, height: 30, count: 1500 }), 450);
  const long = { ...from, count: 100_000_000, top: 4_000_000 };
  const wide = { ...long, per: 3, count: 200_000_000 };
  assert.ok(Math.abs(shownRows({ ...wide, top: keptAt(long, wide) }).first - 2 * shownRows(long).first) <= 2);
});

test("a row is scrolled to only as far as needed, in a list of any length", () => {
  assert.deepEqual([scrolledTo(list, 2), scrolledTo(list, 9), scrolledTo({ ...list, top: 500 }, 9)], [0, 100, 180]);
  const long = { ...list, count: 100_000_000 };
  for (const i of [0, 77_777_777, 99_999_999]) {
    const { first, last } = shownRows({ ...long, top: scrolledTo(long, i) });
    assert.ok(first <= i && i < last, String(i));
  }
});
