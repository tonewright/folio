// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useMemo, useRef, useState } from "react";
import { extractPicks, stopExtracting } from "../backend/backend";
import { faultOf } from "../faults";
import { store, stored } from "../storage";
import { ended, failed, isRunning, started, told, withEntries, withoutEntries } from "./queue";

/** How long a note stays, in milliseconds. */
const NOTED = 3200;

const NOTHING = {
  /** What waits to be extracted. */
  queue: [],
  /** The extraction that runs or ran last, as src/state/queue.js has it, or null. */
  run: null,
  /** What the dialog asks about, as `{ entries, after }`, or null. `after` runs once they are extracted or queued. */
  asked: null,
  /** What was just asked to be queued, as `{ added }`: the entries that were new. Or null. */
  note: null,
};

/** The queue, the extraction that runs, and how a person wants files extracted, which is remembered. */
export function useExtraction() {
  const [state, setState] = useState(NOTHING);
  const [options, setOptions] = useState(() => ({ to: "", format: "ready", textures: "png", ...stored("extract", {}) }));
  // The number of the last run. What an earlier one tells is dropped.
  const last = useRef(0);
  const live = useRef(false);
  const timer = useRef();
  const change = (next) => setState((state) => ({ ...state, ...next(state) }));

  const acts = useMemo(
    () => ({
      add(entries) {
        clearTimeout(timer.current);
        timer.current = setTimeout(acts.dismiss, NOTED);
        change(({ queue }) => {
          const next = withEntries(queue, entries);
          return { queue: next, note: { added: next.slice(queue.length) } };
        });
      },
      remove: (entry) => change(({ queue }) => ({ queue: withoutEntries(queue, [entry]) })),
      clear: () => change(() => ({ queue: [] })),
      dismiss: () => change(() => ({ note: null })),
      ask: (entries, after) => change(() => ({ asked: { entries, after } })),
      cancel: () => change(() => ({ asked: null })),
      /** Leaves the result of a run that has ended. */
      leave: () => change(() => ({ run: null })),
      stop: () => stopExtracting().catch(() => {}),
      /** Forgets everything of a game that closes. */
      reset() {
        last.current += 1;
        if (live.current) acts.stop();
        live.current = false;
        setState(NOTHING);
      },
    }),
    [],
  );
  function setOption(name, value) {
    const next = { ...options, [name]: value };
    store("extract", next);
    setOptions(next);
  }
  /** Extracts `entries`, or the queue without them. */
  async function start(entries) {
    const { to, format, textures } = options;
    const id = (last.current += 1);
    const step = (next) => id === last.current && change(next);
    const end = (next) => {
      if (id === last.current) live.current = false;
      step(next);
    };
    live.current = true;
    change(({ queue }) => ({ run: started({ entries: entries ?? queue, to, queued: !entries }, Date.now()), asked: null }));
    const picks = (entries ?? state.queue).map((entry) => entry.pick);
    const tell = (progress) => step(({ run }) => ({ run: told(run, progress, Date.now()) }));
    try {
      const summary = await extractPicks(picks, to, { format, textures }, tell);
      end(({ run, queue }) => ({
        run: ended(run, summary, Date.now()),
        // What was queued meanwhile waits for the next run.
        queue: run.queued && !summary.stopped ? withoutEntries(queue, run.entries) : queue,
      }));
    } catch (error) {
      end(({ run }) => ({ run: failed(run, faultOf(error), Date.now()) }));
    }
  }
  const queued = useMemo(() => new Set(state.queue.map((entry) => entry.key)), [state.queue]);
  return {
    waiting: state.queue,
    /** The keys of what waits. */
    queued,
    run: state.run,
    running: isRunning(state.run),
    asked: state.asked,
    note: state.note,
    options,
    setOption,
    start,
    ...acts,
  };
}
