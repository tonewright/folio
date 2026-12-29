// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { opener } from "../src/state/opener.js";

test("of the games asked for while one opens, only the last opens and only it is reported", async () => {
  const opened = [];
  const done = [];
  const answers = {};
  const ask = opener(
    (game) => new Promise((answer, fail) => ((answers[game] = { answer, fail }), opened.push(game))),
    (result) => done.push(result),
  );
  const first = ask("a");
  ask("b");
  ask("c");
  answers.a.answer("A");
  await new Promise(setImmediate);
  assert.deepEqual([opened, done], [["a", "c"], []]);
  answers.c.fail("locked");
  await first;
  assert.deepEqual(done, [{ error: { code: "internal", cause: "locked" } }]);
  const again = ask("a");
  answers.a.answer("A");
  await again;
  assert.deepEqual(done.at(-1), { report: "A" });
});

test("a game that is closed while it opens is closed after it, and never reported", async () => {
  const opened = [];
  const done = [];
  const ask = opener(
    async (game) => (opened.push(game), game && "report of " + game),
    (result) => done.push(result),
  );
  const first = ask("a");
  ask(null);
  await first;
  assert.deepEqual([opened, done], [["a", null], [{ report: null }]]);
});
