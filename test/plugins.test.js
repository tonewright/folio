// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { failure } from "../src/faults.js";
import { answer } from "../src/plugins/answer.js";
import { clock } from "../src/plugins/clock.js";
import { itemsOf } from "../src/plugins/items.js";
import { run } from "../src-tauri/src/plugins/sandbox/worker.js";

const FILE = { path: "Game/T.uasset", archive: 2 };
const READS = {
  pixels: async (file) => "pixels of " + file.path + " in " + file.archive,
  bytes: async (_, part, offset, length) => [part, offset, length],
  uses: async () => [{ name: "/Game/U", path: "Game/U.uasset" }, { name: "/Script/Engine", path: null }],
  material: () => Promise.reject(failure("not-a-material")),
};

/** Runs `panel` as the sandbox does, with Folio at the other end, and returns what `done` is told and how often Folio was busy. */
async function played(panel, allowed = Object.keys(READS)) {
  const { port1, port2 } = new MessageChannel();
  let busy = 0;
  const given = { reads: READS, allowed, file: FILE, assets: new Map([["a.bin", "held"]]) };
  const told = await new Promise((resolve) => {
    answer(port1, { ...given, busy: (is) => (busy += is ? 1 : 0) }, (items, failure) => resolve({ items, failure }));
    run(port2, { file: { name: "T" }, language: "de" }, async () => ({ panel }));
  });
  port1.close();
  port2.close();
  return { ...told, busy };
}

test("a plugin gets what it asks for of the open file and its own files", async () => {
  const { items, failure, busy } = await played(async (file, folio) => [
    file.name,
    folio.language,
    await folio.pixels(),
    await folio.bytes({ part: ".uexp", offset: 4, length: 8 }),
    await folio.asset("a.bin"),
    await folio.asset("b.bin"),
    await folio.material().catch((error) => error.message),
  ]);
  const read = ["pixels of Game/T.uasset in 2", [".uexp", 4, 8], "held", null, "This file is not a material."];
  assert.deepEqual([items, failure, busy], [["T", "de", ...read], null, 5]);
});

test("a plugin reads only what its manifest names, and only files that Folio told it of", async () => {
  const errorOf = (work) => async (_, folio) => work(folio).then(() => "read", (error) => error.message);
  const told = async (work, allowed) => (await played(errorOf(work), allowed)).items;
  assert.match(await told((folio) => folio.pixels(), ["bytes"]), /Add "pixels" to the reads/);
  const other = (folio) => folio.open("Game/U.uasset").pixels();
  assert.match(await told(other), /only the files that uses\(\) returned/);
  assert.equal(await told((folio) => folio.uses().then(() => other(folio))), "read");
  assert.match(await told((folio) => folio.uses().then(() => folio.open("Game/Else.uasset").pixels())), /only the files/);
  assert.match(await told((folio) => folio.open(undefined).pixels()), /only the files/);
  const greedy = await played(async (_, folio) => { for (;;) await folio.asset("a.bin"); });
  assert.match(greedy.failure.message, /1,000 things/);
});

/** Returns two ports that close with the test `t`, as an open one keeps the process alive. */
function ports(t) {
  const { port1, port2 } = new MessageChannel();
  t.after(() => (port1.close(), port2.close()));
  return [port1, port2];
}

test("Folio reads one thing at a time for a plugin, and nothing more once the run has ended", { timeout: 60_000 }, async (t) => {
  const [port1, port2] = ports(t);
  let [asked, give, begun, over] = [0, null, 0, 0];
  const reads = { pixels: () => (asked++, new Promise((resolve) => (give = resolve))) };
  const busy = (is) => (is ? begun++ : over++);
  const until = async (is) => {
    do await new Promise((resolve) => setImmediate(resolve));
    while (!is());
  };
  const end = answer(port1, { reads, allowed: ["pixels"], file: FILE, assets: new Map(), busy }, () => {});
  for (let id = 1; id <= 3; id++) port2.postMessage({ id, read: "pixels", args: [null] });
  await until(() => begun === 3);
  assert.equal(asked, 1);
  give("first");
  await until(() => over === 1);
  assert.equal(asked, 2);
  end();
  give("second");
  await until(() => over === 3);
  assert.equal(asked, 2);
});

test("a name that every object has is no read", async (t) => {
  const [port1, port2] = ports(t);
  answer(port1, { reads: READS, allowed: ["constructor"], file: FILE, assets: new Map(), busy() {} }, () => {});
  const error = await new Promise((resolve) => {
    port2.onmessage = ({ data }) => resolve(data.error);
    port2.postMessage({ id: 1, read: "constructor", args: [null] });
  });
  assert.equal(error, "Folio has nothing of this name");
});

test("what a plugin throws is told, and an error that Folio gave it is Folio's own again", async () => {
  assert.equal((await played(() => { throw new Error("no"); })).failure.message, "no");
  assert.equal((await played(undefined)).failure.message, "panel is not a function");
  const own = (await played((_, folio) => folio.material())).failure;
  assert.deepEqual([own.code, own.path], ["not-a-material", null]);
  const other = (await played((_, folio) => folio.uses().then(() => folio.open("Game/U.uasset").material()))).failure;
  assert.equal(other.path, "Game/U.uasset");
  const forged = await played(() => { throw Object.assign(new Error("no"), { code: "not-a-material" }); });
  assert.equal(forged.failure.code, undefined);
});

test("only items that Folio can draw go on, without what else they hold", () => {
  const items = [{ type: "value", label: "A", value: 3, onclick: "x" }];
  assert.deepEqual(itemsOf(items), [{ type: "value", label: "A", value: "3", path: null }]);
  const pixels = { type: "picture", label: "", width: 2, height: 1, rgba: new Uint8Array(8) };
  assert.equal(itemsOf([pixels])[0].bytes.length, 8);
  for (const [wrong, why] of [
    ["text", /must be a list/],
    [[{ type: "html", text: "<b>" }], /Item 1 has no type/],
    [[{ type: "toString" }], /no type/],
    [[null], /no type/],
    [[items[0], { type: "text", text: {} }], /Item 2: text must be/],
    [[{ ...pixels, width: 3 }], /four bytes a pixel/],
    [[{ ...pixels, width: 1e6 }], /up to 1024/],
    [[{ type: "table", columns: ["A"], rows: Array(8001).fill([]) }], /at most 8000/],
    [Array(3).fill({ type: "table", columns: ["A"], rows: Array(3000).fill(["1"]) }), /Item 3: the tables .* 8000 cells/],
    [Array(5).fill({ ...pixels, width: 1024, height: 1024, rgba: new Uint8Array(4 << 20) }), /Item 5: the pictures/],
  ])
    assert.throws(() => itemsOf(wrong), why);
  assert.equal(itemsOf([{ type: "text", text: "a".repeat(9999) }])[0].text.length, 2001);
});

test("a plugin's time stands still while Folio reads for it", () => {
  let [time, due, out] = [0, null, 0];
  const system = { now: () => time, after: (ms, act) => ((due = [time + ms, act]), () => (due = null)) };
  const passes = (ms) => {
    time += ms;
    if (due && time >= due[0]) due[1]();
  };
  const held = clock(100, () => (out += 1), system);
  passes(60);
  held.rest();
  held.rest();
  passes(1000);
  held.go();
  passes(1000);
  held.go();
  passes(39);
  assert.equal(out, 0);
  passes(1);
  assert.equal(out, 1);
  held.rest();
  held.stop();
  held.go();
  assert.equal(due, null);
});
