// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { BarButton, Skeleton } from "@lumen/core";
import { keyOf, useSlow } from "../backend/answer";
import { faultOf } from "../faults";
import { locale, t } from "../i18n";
import { IconClose, IconReload } from "../icons";
import { Problem } from "../parts/failure";
import { Items } from "./items-view";
import { runPlugin } from "./run";
import { wordsOf } from "./words";
import "./panel.css";

/** How long a file stays open before a plugin runs on it, in milliseconds, so that stepping through a list starts none. */
const REST = 120;

/**
 * Runs a plugin whenever `key` changes. Returns the last answer: the `key` that it is of, with the `items` of `runPlugin`
 * or the fault as `error`, and the `path` of the file that it is about.
 */
function useRun(key, plugin, file, engine) {
  const [answer, setAnswer] = useState({ key: null });
  useEffect(() => {
    if (!file) return;
    const running = new AbortController();
    const { signal } = running;
    const timer = setTimeout(async () => {
      const next = await runPlugin(plugin, file, engine, locale, signal).then(
        (items) => ({ items, path: file.path }),
        (error) => ({ error: faultOf(error), path: error?.path ?? file.path }),
      );
      if (!signal.aborted) setAnswer({ ...next, key });
    }, REST);
    return () => {
      clearTimeout(timer);
      running.abort();
    };
  }, [key]);
  return answer;
}

/** What stands where the items will be: a heading and some values. */
const Pending = () => (
  <div className="pluginPending" role="status" aria-label={t("Loading")}>
    {["38%", "26%", "64%", "26%", "64%"].map((width, i) => (
      <Skeleton key={i} width={width} />
    ))}
  </div>
);

/**
 * The one place in which plugins show what they have to say of the open file. `plugin` is the one that shows, and `file` is null
 * while none is open.
 */
export function PluginPanel({ session, file, plugin, act }) {
  const [turn, setTurn] = useState(0);
  const key = keyOf(session.id, plugin.id, plugin.sum, file?.path, file?.archive, turn);
  const answer = useRun(key, plugin, file, session.report.engine);
  const pending = !!file && answer.key !== key;
  const slow = useSlow(pending);
  const { name } = wordsOf(plugin.manifest);

  function content() {
    if (!file) return <p>{t("Open a file first.")}</p>;
    if (!answer.key || slow) return <Pending />;
    if (answer.error) return <Problem fault={answer.error} file={answer.path} />;
    if (!answer.items?.length) return <p>{t("Nothing to show for this file.")}</p>;
    return <Items items={answer.items} open={(path) => act.open({ path, archive: null })} />;
  }
  return (
    <aside className="pluginPanel" aria-label={name} aria-busy={pending}>
      <header>
        <h2>{name}</h2>
        <BarButton small label={t("Run again")} disabled={!file} onClick={() => setTurn((turn) => turn + 1)}>
          <IconReload />
        </BarButton>
        <BarButton small label={t("Close")} onClick={() => act.showPlugin(null)}>
          <IconClose />
        </BarButton>
      </header>
      <div className="pluginItems">{content()}</div>
    </aside>
  );
}
