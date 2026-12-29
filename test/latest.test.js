// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { Latest } from "../src/backend/latest.js";

/** Lets every timer that is due and every promise that is settled run. */
const settle = () => new Promise((done) => setTimeout(done, 5));

/** Returns a `Latest`, and questions that are answered by hand. */
function start() {
  const changes = [];
  const latest = new Latest(() => changes.push(latest.answer));
  const asked = [];
  const load = (name) => () => new Promise((answer, fail) => asked.push({ name, answer, fail }));
  return { latest, asked, changes, load };
}

test("a late answer to an earlier question is dropped, even to the same key", async () => {
  const { latest, asked, changes, load } = start();
  for (const name of ["a", "b", "a"]) {
    latest.ask(name, load(name));
    await settle();
  }
  asked[1].answer("late b");
  asked[0].answer("late a");
  await settle();
  assert.deepEqual([latest.answer.key, changes.length], [null, 0]);
  asked[2].answer("a");
  await settle();
  assert.deepEqual(changes, [{ key: "a", value: "a" }]);
});

test("a question that is replaced before its delay is never asked", async () => {
  const { latest, asked, load } = start();
  latest.ask("j", load("j"), 1);
  latest.ask("ja", load("ja"), 1);
  await settle();
  assert.deepEqual(
    asked.map(({ name }) => name),
    ["ja"],
  );
});

test("an answer is kept for its key, and a failure is asked for again", async () => {
  const { latest, asked, load } = start();
  latest.ask("a", load("a"));
  await settle();
  asked[0].fail("the game runs");
  await settle();
  assert.deepEqual(latest.answer.error, { code: "internal", cause: "the game runs" });
  for (const again of ["asked", "kept"]) {
    latest.ask(null);
    latest.ask("a", load(again));
    await settle();
    asked[1].answer("a");
    await settle();
  }
  assert.deepEqual([asked.length, latest.answer], [2, { key: "a", value: "a" }]);
});

test("an act waits for its answer, and is dropped with its question", async () => {
  const { latest, asked, load } = start();
  const acts = [];
  latest.ask("a", load("a"));
  latest.whenReady((value) => acts.push(["dropped", value]));
  latest.ask("b", load("b"));
  latest.whenReady((value) => acts.push(["waited", value]));
  await settle();
  asked[0].answer("b");
  await settle();
  latest.whenReady((value) => acts.push(["at once", value]));
  assert.deepEqual(acts, [
    ["waited", "b"],
    ["at once", "b"],
  ]);
});

test("forgetting drops the answer and whatever is on its way", async () => {
  const { latest, asked, load } = start();
  latest.ask("a", load("a"));
  await settle();
  latest.forget();
  asked[0].answer("a");
  await settle();
  assert.deepEqual(latest.answer, { key: null });
});

test("a retry asks again only for the present question, and only if it failed", async () => {
  const { latest, asked, load } = start();
  latest.ask("a", load("a"));
  await settle();
  latest.retry();
  asked[0].fail("the game runs");
  await settle();
  latest.retry();
  await settle();
  assert.equal(asked.length, 2);
  asked[1].answer("a");
  await settle();
  latest.retry();
  await settle();
  assert.deepEqual([latest.answer, asked.length], [{ key: "a", value: "a" }, 2]);
});
