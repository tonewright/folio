// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { stretched } from "../src/parts/stretch.js";

test("a pane follows the pointer until it or the one beside it is at its least", () => {
  const limits = { least: 180, room: 100 };
  assert.deepEqual([40, -40, -900, 900].map((by) => stretched(250, by, limits)), [290, 210, 180, 350]);
  assert.equal(stretched(250, 40, { least: 180, room: -20 }), 250);
});
