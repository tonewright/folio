// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The page of a sandbox. It has an origin that nothing else has, and starts a worker with the plugin, which gets a port to
// Folio. A worker has no page, so it can neither draw nor go to another address, and it can be stopped at any time.

const addressOf = (text) => URL.createObjectURL(new Blob([text], { type: "text/javascript" }));

addEventListener(
  "message",
  ({ data: { code, job }, ports }) => {
    const [run, plugin] = [new URL("/worker.js", location.href).href, addressOf(code)].map((address) => JSON.stringify(address));
    // Chromium starts no worker as a module here, so this one imports the modules itself.
    const start = `onmessage = ({ data, ports: [port] }) => import(${run}).then(({ run }) => run(port, data, () => import(${plugin})));`;
    new Worker(addressOf(start)).postMessage(job, ports);
  },
  { once: true },
);
parent.postMessage("ready", "*");
