// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Checks in a built Folio that a plugin cannot get out of its sandbox: `npm run sandbox`. The rules that need no browser are in
// test/plugins.test.js.

import assert from "node:assert/strict";
import { createServer } from "node:http";
import { fileURLToPath } from "node:url";
import { driven, sleep } from "../drive.js";

const PORT = 9377;
const reached = [];
const server = createServer((request, response) => {
  reached.push(request.url);
  response.setHeader("Access-Control-Allow-Origin", "*").end();
});
server.on("upgrade", (request, socket) => {
  reached.push(request.url);
  socket.destroy();
});
await new Promise((done) => server.listen(PORT, "127.0.0.1", done));

const env = { FOLIO_PLUGINS: fileURLToPath(new URL("plugins", import.meta.url)) };
await driven({ env }, async ({ run, click, open }) => {
  /** Waits for the panel to show what `selector` finds. */
  async function shown(selector, seconds) {
    for (let i = 0; i < seconds * 5; i++) {
      if (await run((selector) => !!document.querySelector(".pluginPanel " + selector), selector)) return;
      await sleep(200);
    }
    throw new Error("The panel does not show " + selector);
  }
  async function show(plugin) {
    await click(".pluginButton button");
    await click(".menu button", plugin);
  }
  await open({ language: "en" });
  for (const folder of ["Client", "Content", "Art"]) await click(".branch", folder);
  await click(".tile", "T_Jade");
  await show("Hostile");
  await shown(".pluginValue", 10);
  const read = () => [...document.querySelectorAll(".pluginValue")].map((item) => [item.children[0], item.children[1]].map((e) => e.textContent));
  const ways = await run(read);
  for (const [label, value] of ways) console.log(label.padEnd(32), value);
  const left = ways.filter(([, value]) => !value.startsWith("shut")).map(([label]) => label);
  assert.deepEqual(left, ["WebAssembly, as it may", "bytes, as it may"]);
  assert.deepEqual(reached, [], "a request arrived");
  assert.equal(await run(() => document.querySelectorAll(".pluginItems :is(img, b)").length), 0, "markup was drawn");

  await show("Endless");
  // One that takes no room gets the least priority, and a busy PC lets it stand still.
  assert.ok(await run(() => document.querySelector("iframe").checkVisibility()), "the frame of a sandbox is hidden");
  await shown(".problem", 14);
  assert.match(await run(() => document.querySelector(".pluginPanel .problem").textContent), /took too long/);
  assert.equal(await run(() => document.querySelectorAll("iframe").length), 0, "a sandbox was left");
  assert.equal(await run(() => document.querySelectorAll(".pluginPanel").length), 1, "there is more than one panel");
});
server.close();
console.log("No way out");
