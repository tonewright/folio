// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { addPlugin, allowPlugin, askedPlugin, findPlugins, openPlugins, readOffer, removePlugin } from "../backend/backend";
import { diagnostic } from "../i18n";

export const EXTENSION = "folioplugin";
const isPacked = (path) => path.toLowerCase().endsWith("." + EXTENSION);

/**
 * The plugins on this PC, as `findPlugins` returns them, and those `running` that are on. They are looked for again when the
 * person returns to the window, as another program can add them.
 *
 * `offer(path)` asks about a packed plugin, as does dropping one on the window or starting Folio with it: `offered` is then
 * what `readOffer` returns with its `path`, or the `error` that it cannot be added for, until it is accepted or declined. For a
 * plugin to turn on it has its id as `held`.
 */
export function usePlugins() {
  const [state, setState] = useState({ plugins: [], folder: null, opens: false });
  const [offered, setOffered] = useState(null);
  const [error, setError] = useState("");
  const last = useRef(0);

  async function load() {
    const turn = ++last.current;
    const found = await findPlugins();
    if (turn === last.current) setState(found);
  }
  /** Changes a plugin of the list, and shows what comes of it. */
  async function change(call, ...args) {
    try {
      await call(...args);
      setError("");
    } catch (e) {
      setError(diagnostic(String(e)));
    } finally {
      await load().catch(() => {});
    }
  }
  const offer = (path) =>
    readOffer(path).then(
      (held) => setOffered({ ...held, path }),
      (e) => setOffered({ path, error: diagnostic(String(e)) }),
    );

  useEffect(() => {
    const again = () => load().catch(() => {});
    again();
    askedPlugin().then((path) => path && offer(path));
    window.addEventListener("focus", again);
    const dropped = getCurrentWebview().onDragDropEvent(({ payload }) => {
      const path = payload.type === "drop" && payload.paths.find(isPacked);
      if (path) offer(path);
    });
    return () => {
      window.removeEventListener("focus", again);
      dropped.then((forget) => forget());
    };
  }, []);

  return {
    ...state,
    running: state.plugins.filter(({ on }) => on).sort((a, b) => a.manifest.name.localeCompare(b.manifest.name)),
    error,
    offered,
    offer,
    decline: () => setOffered(null),
    accept: () =>
      (offered.held ? allowPlugin(offered.held, offered.sum) : addPlugin(offered.path, offered.sum)).then(
        () => {
          setOffered(null);
          return load();
        },
        (e) => setOffered({ ...offered, error: diagnostic(String(e)) }),
      ),
    /** Asks about a plugin that is here but off. It may have come, or changed, without a question. */
    turnOn: ({ id, manifest, sum }) => setOffered({ held: id, manifest, sum }),
    turnOff: (id) => change(allowPlugin, id, null),
    remove: (id) => change(removePlugin, id),
    setOpens: (ours) => change(openPlugins, ours),
  };
}
