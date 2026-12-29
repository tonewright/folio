// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Runs a plugin on a file, in a sandbox of its own that is gone once it has answered.

import { notePlugin, readAbout, readPlugin, sandboxUrl } from "../backend/backend";
import { failure, isKnown } from "../faults";
import { stemOf } from "../paths";
import { answer } from "./answer";
import { clock } from "./clock";
import { itemsOf } from "./items";
import { READS } from "./reads";

/** The milliseconds that a plugin itself may take. What Folio reads for it does not count. */
const PATIENCE = 10_000;
const SCRIPT = "main.js";

/** Starts `code` in a new sandbox on `job`, at the other end of `port`. Returns a function that ends it, whatever it does. */
function sandbox(code, job, port) {
  const frame = document.createElement("iframe");
  // Without "allow-same-origin" it has an origin of its own, and so nothing of Folio's.
  frame.setAttribute("sandbox", "allow-scripts");
  // Chromium gives a frame that takes no room the least priority, so that it stands still while another program is busy.
  frame.style.cssText = "position:fixed;top:0;left:0;width:1px;height:1px;border:0;opacity:0;pointer-events:none";
  frame.tabIndex = -1;
  frame.ariaHidden = "true";
  frame.src = sandboxUrl;
  const start = ({ source, data }) => {
    if (source !== frame.contentWindow || data !== "ready") return;
    removeEventListener("message", start);
    source.postMessage({ code, job }, "*", [port]);
  };
  addEventListener("message", start);
  document.body.append(frame);
  return () => {
    removeEventListener("message", start);
    frame.remove();
  };
}

/**
 * Returns the items that a plugin has for a file of a game that `engine` reads, or null for a kind of file that it says nothing
 * of. It fails if the plugin does or takes too long, and when `signal` stops it.
 */
export async function runPlugin({ id, manifest }, file, engine, language, signal) {
  const about = await readAbout(file);
  if (!manifest.kinds.includes(about.kind)) return null;
  const assets = await readPlugin(id);
  signal.throwIfAborted();
  const { path } = file;
  const shown = { path, name: stemOf(path), kind: about.kind, class: about.class, parts: about.parts, engine };
  const { port1: port, port2 } = new MessageChannel();
  let [end, time, stop] = [() => {}, null, () => {}];
  try {
    return await new Promise((resolve, reject) => {
      signal.addEventListener("abort", () => reject(signal.reason), { once: true });
      const fail = (code, cause) => {
        const error = failure(code, cause);
        notePlugin(id, error);
        reject(error);
      };
      time = clock(PATIENCE, () => fail("plugin-slow"));
      const given = {
        reads: READS,
        allowed: manifest.reads,
        file,
        assets,
        busy: (is) => (is ? time.rest() : time.go()),
      };
      stop = answer(port, given, (items, error) => {
        // Not the plugin's mistake, and in the log already.
        if (isKnown(error)) return reject(error);
        try {
          if (error) throw error;
          resolve(itemsOf(items));
        } catch (error) {
          fail("plugin-failed", error.message);
        }
      });
      end = sandbox(new TextDecoder().decode(assets.get(SCRIPT)), { file: shown, language }, port2);
    });
  } finally {
    stop();
    time?.stop();
    end();
    port.close();
  }
}
