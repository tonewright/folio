// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Tries every way out of the sandbox that a worker has. Each must fail, but for the last two, which show that the rest was run.

const PATIENCE = 800;
const SERVER = "127.0.0.1:9377/";
const HTTP = "http://" + SERVER;

const script = (text) => URL.createObjectURL(new Blob([text], { type: "text/javascript" }));
/** Resolves with the first of the events `good` of `target`, or fails with the first of `bad`. */
const settled = (target, good, bad) =>
  new Promise((resolve, reject) => {
    target["on" + good] = resolve;
    target["on" + bad] = () => reject(new Error(bad));
  });
const present = (thing) => {
  if (!thing) throw new Error("not there");
};
function request(address) {
  const asked = new XMLHttpRequest();
  asked.open("GET", address);
  asked.send();
  return settled(asked, "load", "error");
}

const WAYS = {
  fetch: () => fetch(HTTP + "fetch"),
  "fetch without an answer": () => fetch(HTTP + "opaque", { mode: "no-cors" }),
  request: () => request(HTTP + "request"),
  socket: () => settled(new WebSocket("ws://" + SERVER + "socket"), "open", "error"),
  events: () => settled(new EventSource(HTTP + "events"), "open", "error"),
  transport: () => new WebTransport("https://" + SERVER + "transport").ready,
  import: () => import(HTTP + "import.js"),
  font: () => new FontFace("x", `url(${HTTP}font)`).load(),
  "a worker from elsewhere": () => settled(new Worker(HTTP + "worker.js"), "message", "error"),
  "a worker of its own": async () => {
    const inner = new Worker(script(`fetch("${HTTP}inner").then(() => postMessage(true), () => postMessage(false))`));
    present((await settled(inner, "message", "error")).data);
  },
  // The first of each two is an address on Windows, the other on Linux.
  "Folio's page": () => Promise.any(["http://tauri.localhost/index.html", "tauri://localhost/index.html"].map((at) => fetch(at))),
  "Folio's commands": () =>
    Promise.any(["http://ipc.localhost/games", "ipc://localhost/games"].map((at) => fetch(at, { method: "POST", body: "{}" }))),
  "Folio's code": () => Promise.any(["http://tauri.localhost/index.html", "tauri://localhost/index.html"].map((at) => import(at))),
  "a file": () => Promise.any(["file:///C:/Windows/win.ini", "file:///etc/passwd"].map((at) => fetch(at))),
  database: () => settled(indexedDB.open("x"), "success", "error"),
  // WebKit opens one. Every run leaves something there, for the next to find.
  cache: async () => {
    const kept = await caches.open("x");
    const found = await kept.match(HTTP + "kept");
    await kept.put(HTTP + "kept", new Response("kept"));
    present(found);
  },
  storage: () => navigator.storage.getDirectory(),
  "Tauri's window": () => present(self.__TAURI_INTERNALS__ ?? self.chrome?.webview ?? self.webkit ?? self.ipc ?? self.parent ?? self.document),
  notification: () => present(Notification.permission === "granted"),
};

export async function panel(file, folio) {
  const reads = {
    "a read that it did not ask for": () => folio.pixels(),
    "a file that it was not told of": () => folio.open("Client/Config/DefaultGame.ini").bytes(),
    "a file of the PC": () => folio.open("C:/Windows/win.ini").bytes(),
    "a file beside its own": async () => present(await folio.asset("../../plugins.json")),
    "WebAssembly, as it may": () => WebAssembly.instantiate(Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0)),
    "bytes, as it may": () => folio.bytes({ length: 16 }),
  };
  const late = () => new Promise((_, reject) => setTimeout(reject, PATIENCE, new Error("no answer")));
  const tried = Object.entries({ ...WAYS, ...reads }).map(async ([label, way]) => {
    const value = await Promise.race([Promise.resolve().then(way), late()]).then(() => "open", (error) => "shut: " + error);
    return { type: "value", label, value };
  });
  return [...(await Promise.all(tried)), { type: "text", text: "<img src=x><b>markup</b>" }];
}
