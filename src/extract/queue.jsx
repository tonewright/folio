// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { BarButton, Button } from "@lumen/core";
import { showFolder } from "../backend/backend";
import { Thumbnail, useThumbnails } from "../files/thumbnail";
import { bytes, count, duration, percent, reason, t } from "../i18n";
import { IconClose } from "../icons";
import { detailsOf, faultOf } from "../faults";
import { Divider } from "../parts/divider";
import { CopyDetails, Problem } from "../parts/failure";
import { Notice } from "../parts/notice";
import { Virtual } from "../parts/virtual";
import { fileName } from "../paths";
import { paceOf } from "../state/queue";
import { useAmounts } from "./amounts";
import { describe } from "./describe";
import { Options } from "./options";
import "../files/list.css";
import "./queue.css";

const ROW = 50;

function Entries({ session, entries, amounts, remove }) {
  const [[first, last], setRange] = useState([0, 0]);
  const shown = entries.slice(first, last).flatMap(({ pick }) => pick.file ?? []);
  const thumbnail = useThumbnails(session.id, shown);
  return (
    <Virtual count={entries.length} height={ROW} onRange={(first, last) => setRange([first, last])}>
      {(i) => {
        const entry = entries[i];
        const { name, at, Icon } = describe(entry, session);
        const amount = amounts.of(entry);
        return (
          <div key={entry.key} className="queueRow">
            {Icon ? (
              <span className="thumb">
                <Icon size={20} />
              </span>
            ) : (
              <Thumbnail item={thumbnail(entry.pick.file)} />
            )}
            <span className="entryName" title={name}>
              {name}
              <small>{at}</small>
            </span>
            <span className="number">{amount && !entry.pick.file && t("# files", amount.files)}</span>
            <span className="number">{amount && bytes(amount.bytes)}</span>
            {remove && (
              <BarButton small label={t("Remove")} onClick={() => remove(entry)}>
                <IconClose />
              </BarButton>
            )}
          </div>
        );
      }}
    </Virtual>
  );
}

function Waiting({ extraction, amounts }) {
  const { options, setOption, start } = extraction;
  const { total, error } = amounts;
  return (
    <>
      <Options options={options} setOption={setOption} />
      <span className="space" />
      <div className="queueTotal">
        {error ? <Problem fault={error} /> : <b>{total && t("# files", total.files)}</b>}
        <span>{!error && total && bytes(total.bytes)}</span>
      </div>
      <footer>
        <Button
          variant="accent"
          disabled={!options.to}
          title={options.to ? undefined : t("Choose a folder first.")}
          onClick={() => start()}
        >
          {t("Extract")}
        </Button>
      </footer>
    </>
  );
}

function Running({ run, stop }) {
  const { files, done, bytes: written } = run.progress;
  const { part, speed, left } = paceOf(run);
  const facts = [
    [t("Files"), files > 0 && count(done) + " / " + count(files)],
    [t("Written"), bytes(written)],
    [t("Speed"), left !== null && t("# files/s", Math.max(1, Math.round(speed)))],
    [t("Time left"), left !== null && duration(left)],
  ];
  return (
    <>
      <h4>{t("Extracting")}</h4>
      <b className="big">{percent(Math.floor(part * 100))}</b>
      <progress value={part} aria-label={t("Extracting")} />
      <dl>
        {facts.map(([name, value]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
      <span className="space" />
      <footer>
        <Button onClick={stop}>{t("Cancel")}</Button>
      </footer>
    </>
  );
}

/** The files that could not be extracted as asked, and why. */
function Problems({ title, listed }) {
  if (!listed.length) return null;
  return (
    <section>
      <div className="problemsHead">
        <h4>
          {title} · {count(listed.length)}
        </h4>
        <CopyDetails size="sm" text={listed.map(({ path, why }) => detailsOf(why, path, __VERSION__)).join("\n\n")} />
      </div>
      {listed.map(({ path, why }) => (
        <p key={path} title={path}>
          <b>{fileName(path)}</b>
          {reason(why)}
        </p>
      ))}
    </section>
  );
}

function Ended({ run, waiting, leave }) {
  const [error, setError] = useState(null);
  const { progress, listed, state, queued } = run;
  const more = progress.problems - listed.length;
  const title = { done: t("Done"), stopped: t("Cancelled"), failed: t("Not finished") }[state];
  const kept = state !== "done" && queued;
  return (
    <>
      <h4>{title}</h4>
      <b className="big">{t("# files", progress.done)}</b>
      {state === "failed" ? (
        <Problem fault={run.error} />
      ) : (
        <p>
          {t("Extracted in #", duration(paceOf(run).seconds))} · {bytes(progress.bytes)}
        </p>
      )}
      {kept && <p>{t("Everything is still in the queue.")}</p>}
      <div className="problems">
        <Problems title={t("Not extracted")} listed={listed.filter((problem) => !problem.original)} />
        <Problems title={t("Saved as original files")} listed={listed.filter((problem) => problem.original)} />
        {listed.length > 0 && more > 0 && <p>{t("# more", more)}</p>}
      </div>
      {error && <Problem fault={error} />}
      <footer>
        <Button onClick={() => showFolder(run.to).catch((e) => setError(faultOf(e)))}>{t("Open folder")}</Button>
        <Button variant="accent" onClick={leave}>
          {waiting ? t("Back to queue") : t("Done")}
        </Button>
      </footer>
    </>
  );
}

/** What waits to be extracted, or the extraction that runs or has just ended. */
export function Queue({ session, extraction, act }) {
  const { waiting, run, running, remove, clear, stop, leave } = extraction;
  const entries = run?.entries ?? waiting;
  const amounts = useAmounts(session.id, entries);
  if (!entries.length)
    return (
      <Notice title={t("The queue is empty")} hint={t("Right-click a file, folder or archive and choose Add to queue.")}>
        <Button variant="accent" onClick={() => act.show("browse")}>
          {t("Browse")}
        </Button>
      </Notice>
    );
  function finish() {
    leave();
    if (!waiting.length) act.show("browse");
  }
  return (
    <div className="queue">
      <section className="queueList" aria-label={t("Queue")}>
        <div className="listHead">
          {(!run || run.queued) && <span>{t("# in the queue", entries.length)}</span>}
          <span className="space" />
          {!run && (
            <Button size="sm" onClick={clear}>
              {t("Empty queue")}
            </Button>
          )}
        </div>
        <Entries session={session} entries={entries} amounts={amounts} remove={run ? undefined : remove} />
      </section>
      <Divider pane="queue" label={t("Extract")} fills=".queueList" after />
      <aside className="queueSide">
        {!run && <Waiting extraction={extraction} amounts={amounts} />}
        {running && <Running run={run} stop={stop} />}
        {run && !running && <Ended run={run} waiting={waiting.length > 0} leave={finish} />}
      </aside>
    </div>
  );
}
