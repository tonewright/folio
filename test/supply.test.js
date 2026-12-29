// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { Supply } from "../src/backend/supply.js";

const settle = () => new Promise((done) => setTimeout(done, 5));

/** Returns a `Supply`, the batches it asked for, and `load`, whose batches are answered by hand. */
function start(options) {
  const asked = [];
  let changes = 0;
  const supply = new Supply(() => (changes += 1), options);
  const load = (keys) => new Promise((answer, fail) => asked.push({ keys, answer, fail }));
  return { supply, load, asked, changes: () => changes };
}
const upper = async (keys) => keys.map((key) => key.toUpperCase());

test("only what is wanted last is loaded, a batch at a time", async () => {
  const { supply, load, asked } = start({ batch: 2 });
  supply.want(["a", "b", "c", "d"], load);
  supply.want(["b", "e"], load);
  asked[0].answer(["A", "B"]);
  await settle();
  assert.deepEqual(
    asked.map(({ keys }) => keys),
    [["a", "b"], ["e"]],
  );
  assert.deepEqual([supply.get("a"), supply.get("c"), supply.get("e")], ["A", undefined, undefined]);
});

test("a piece that cannot be loaded is null, and does not hold up the others", async () => {
  const { supply, load, asked } = start();
  supply.want(["a", "b"], load);
  asked[0].fail("damaged");
  await settle();
  asked[1].answer(["B"]);
  await settle();
  assert.deepEqual([supply.get("a"), supply.get("b")], [null, "B"]);
});

test("what failed is asked for again only when told to, with the error dropped", async () => {
  const { supply, load, asked } = start();
  supply.want(["a"], load);
  asked[0].fail("busy");
  await settle();
  supply.want(["a"], load);
  assert.deepEqual([asked.length, supply.error], [1, { code: "internal", cause: "busy" }]);
  supply.retry();
  asked[1].answer(["A"]);
  await settle();
  assert.deepEqual([supply.get("a"), supply.error], ["A", null]);
  supply.retry();
  assert.equal(asked.length, 2);
});

test("the oldest pieces are dropped, but none that is wanted", async () => {
  const { supply } = start({ batch: 9, keep: 2 });
  supply.want(["a", "b"], upper);
  await settle();
  supply.want(["b", "c", "d"], upper);
  await settle();
  assert.deepEqual(
    ["a", "b", "c", "d"].map((key) => supply.get(key)),
    [undefined, "B", "C", "D"],
  );
});

test("forgetting drops what is held and what is on its way, and the same key can be asked for again", async () => {
  const { supply, load, asked } = start();
  supply.want(["a"], load);
  supply.forget();
  supply.want(["a"], load);
  asked[0].answer(["old"]);
  await settle();
  assert.equal(supply.get("a"), undefined);
  asked[1].answer(["new"]);
  await settle();
  assert.equal(supply.get("a"), "new");
});
