// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Starts a built Folio on the sample and drives its window. The README's pictures are taken with it, and the sandbox checked.

import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const PORT = 9333;
export const root = fileURLToPath(new URL("../", import.meta.url));
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** Makes the sample and returns the profile of its game. */
function sample() {
  const folder = join(root, "local/sample");
  const { status } = spawnSync("npm run sample", { cwd: root, shell: true, stdio: "inherit" });
  if (status) throw new Error("The sample was not made");
  return { id: "sample", name: "Kiln", folders: [folder], keyfile: "", mappings: join(folder, "Study.usmap"), engine: "ue4", process: "" };
}

/** Returns the address by which the page of the window that has just opened is driven. */
async function address() {
  for (let i = 0; i < 80; i++) {
    await sleep(250);
    const pages = await fetch(`http://127.0.0.1:${PORT}/json`).then((answer) => answer.json(), () => []);
    const page = pages.find(({ type, url }) => type === "page" && url.includes("tauri"));
    if (page) return page.webSocketDebuggerUrl;
  }
  throw new Error("Folio did not open");
}

/** Returns a function that calls the browser's own commands. */
async function connect() {
  const socket = new WebSocket(await address());
  await new Promise((done) => (socket.onopen = done));
  const waiting = new Map();
  socket.onmessage = ({ data }) => {
    const { id, result } = JSON.parse(data);
    waiting.get(id)?.(result);
    waiting.delete(id);
  };
  let last = 0;
  return (method, params) =>
    new Promise((done) => {
      waiting.set(++last, done);
      socket.send(JSON.stringify({ id: last, method, params }));
    });
}

/** Removes a folder, once the browser that Folio leaves behind has let go of it. */
async function emptied(folder) {
  for (let tries = 20; ; tries--) {
    await sleep(500);
    try {
      return rmSync(folder, { recursive: true, force: true });
    } catch (error) {
      if (!tries) throw error;
    }
  }
}

/**
 * Starts Folio with `env` and with folders of its own, so that nothing of whoever runs this shows or changes. `prepare(data)`
 * fills its data folder first. Then `work({ send, run, click, open })` drives it, and Folio ends with it.
 */
export async function driven({ env = {}, prepare = () => {} }, work) {
  const game = sample();
  const own = mkdtempSync(join(tmpdir(), "folio-driven-"));
  const data = join(own, "data");
  prepare(data);
  const browser = { WEBVIEW2_USER_DATA_FOLDER: own, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` };
  const folio = spawn(join(root, "src-tauri/target/release/folio.exe"), {
    stdio: "ignore",
    env: { ...process.env, ...browser, FOLIO_DATA: data, ...env },
  });
  try {
    const send = await connect();
    /** Runs `work` in the page with `values`, and returns what it does. */
    async function run(work, ...values) {
      const expression = `(${work})(...${JSON.stringify(values)})`;
      const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
      if (exceptionDetails) throw new Error(exceptionDetails.exception.description);
      return result.value;
    }
    /** Waits for the element that `selector` finds and that holds `words`, or the one at `at`, and sends it a click. */
    async function click(selector, words = "", { at = 0, type = "click", ctrlKey = false, wait = 400 } = {}) {
      const press = async (selector, words, at, type, ctrlKey) => {
        const find = () => [...document.querySelectorAll(selector)].filter((element) => element.textContent.includes(words))[at];
        for (let i = 0; i < 100 && !find(); i++) await new Promise((done) => setTimeout(done, 100));
        const found = find();
        if (!found) throw new Error("Nothing at " + selector + " " + words);
        found.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, ctrlKey, clientX: 300, clientY: 300 }));
      };
      await run(press, selector, words, at, type, ctrlKey);
      await sleep(wait);
    }
    /** Opens the sample with `settings` stored. */
    async function open(settings) {
      const start = (stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem("folio." + key, JSON.stringify(value));
        location.reload();
      };
      await run(start, { games: [game], last: game.id, ...settings });
      await sleep(2500);
    }
    await sleep(2000);
    await work({ send, run, click, open });
  } finally {
    folio.kill();
    await emptied(own);
  }
}
