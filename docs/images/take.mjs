// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Takes the pictures of the README in every language, of the sample in a built Folio: `npm run pictures`.

import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";

const PORT = 9333;
const SIZE = { width: 1280, height: 800, deviceScaleFactor: 1.25, mobile: false };
const here = fileURLToPath(new URL(".", import.meta.url));
const root = fileURLToPath(new URL("../../", import.meta.url));
const languages = readdirSync(join(root, "src/locales")).map((file) => basename(file, ".json"));
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

const sample = join(root, "local/sample");
const { status } = spawnSync("npm run sample", { cwd: root, shell: true, stdio: "inherit" });
if (status) throw new Error("The sample was not made");
const mappings = join(sample, "Study.usmap");
const game = { id: "sample", name: "Kiln", folders: [sample], keyfile: "", mappings, engine: "ue4", process: "" };

// A window with a profile of its own, so that no game or setting of whoever runs this shows.
const profile = mkdtempSync(join(tmpdir(), "folio-pictures-"));
const folio = spawn(join(root, "src-tauri/target/release/folio.exe"), {
  stdio: "ignore",
  env: {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
  },
});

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

try {
  const send = await connect();
  /** Runs `work` in the page with `values`. */
  async function run(work, ...values) {
    const expression = `(${work})(...${JSON.stringify(values)})`;
    const { exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception.description);
  }
  /** Waits for the element that `selector` finds and that holds `words`, or the one at `at`, and sends it a click. */
  async function click(selector, words = "", { at = 0, type = "click", ctrlKey = false, wait = 400 } = {}) {
    const press = async (selector, words, at, type, ctrlKey) => {
      const find = () => [...document.querySelectorAll(selector)].filter((element) => element.textContent.includes(words))[at];
      for (let i = 0; i < 100 && !find(); i++) await new Promise((done) => setTimeout(done, 100));
      const found = find();
      found.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, ctrlKey, clientX: 300, clientY: 300 }));
    };
    await run(press, selector, words, at, type, ctrlKey);
    await sleep(wait);
  }

  await sleep(2000);
  await send("Emulation.setDeviceMetricsOverride", SIZE);
  for (const language of languages) {
    const folder = join(here, language);
    mkdirSync(folder, { recursive: true });
    async function take(name, wait = 1500) {
      await sleep(wait);
      const { data } = await send("Page.captureScreenshot", { format: "webp", quality: 84 });
      writeFileSync(join(folder, name + ".webp"), Buffer.from(data, "base64"));
    }
    await run((language, game) => {
      localStorage.setItem("folio.games", JSON.stringify([game]));
      localStorage.setItem("folio.last", JSON.stringify(game.id));
      localStorage.setItem("folio.language", JSON.stringify(language));
      localStorage.setItem("folio.extract", JSON.stringify({ to: "D:\\Extracted" }));
      location.reload();
    }, language, game);
    await sleep(2500);
    for (const folder of ["Client", "Content", "Art"]) await click(".branch", folder);
    await take("browse");
    await click(".tile", "SM_Elixir");
    await take("model", 2500);
    await click(".entryRow", "MI_JadeGlass");
    await take("material");
    await click(".branch", "Data");
    await click(".tile", "DT_Glazes");
    await take("table");
    await click(".branch", "Art");
    for (const name of ["SM_Elixir", "T_Jade", "T_Orchid", "T_Lagoon"]) await click(".tile", name, { ctrlKey: true });
    await click(".marksBar button", "", { at: 1 });
    await click(".branch", "Data", { type: "contextmenu" });
    await click(".menu button", "", { at: 1 });
    await click(".rail button", "", { at: 2 });
    await take("queue");
    console.log(language);
  }
} finally {
  folio.kill();
  await sleep(1000);
  rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
}
