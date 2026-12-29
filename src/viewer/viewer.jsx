// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { Button, LineTabs } from "@lumen/core";
import { keyOf, useAnswer, useSlow } from "../backend/answer";
import { readAbout } from "../backend/backend";
import { KINDS } from "../files/kinds";
import { bytes, t } from "../i18n";
import { Problem } from "../parts/failure";
import { Guard } from "../parts/guard";
import { fileName } from "../paths";
import { fileEntry } from "../state/queue";
import { FactsSlot } from "./loaded";
import { PreviewSkeleton } from "./skeleton";
import { Unavailable } from "./unavailable";
import { VIEWS } from "./views";
import "./viewer.css";

/** The archive that a file is read from, and any others that hold it, each of which opens the file as it is there. */
function Origin({ report, file, about, act }) {
  const nameOf = (archive) => report.archives.find((row) => row.archive === archive)?.name;
  const { archive, holders, current } = about;
  const others = holders.filter((holder) => holder !== archive);
  const open = (holder) => (
    <button key={holder} type="button" className="link" onClick={() => act.open({ path: file.path, archive: holder })}>
      {nameOf(holder)}
    </button>
  );
  return (
    <>
      <span>{nameOf(archive)}</span>
      {!current && <span className="replaced">{t("Not used by the game")}</span>}
      {others.length > 0 && (
        <span>
          {t("Also in")} {others.flatMap((holder, i) => (i ? [", ", open(holder)] : [open(holder)]))}
        </span>
      )}
    </>
  );
}

/** Buttons to extract a file, now or with others. */
function ExtractButtons({ file, extraction }) {
  const entry = fileEntry(file);
  const queued = extraction.queued.has(entry.key);
  return (
    <div className="fileActions">
      <Button size="sm" disabled={queued} onClick={() => extraction.add([entry])}>
        {queued ? t("In the queue") : t("Add to queue")}
      </Button>
      <Button size="sm" variant="accent" onClick={() => extraction.ask([entry])}>
        {t("Extract")}
      </Button>
    </div>
  );
}

/** One open file: what it is, and a tab for each way to look at it. `view` is the tab that was chosen last. */
export function Viewer({ session, file, view, act, extraction }) {
  const [slot, setSlot] = useState(null);
  const load = async () => ({ file, about: await readAbout(file) });
  const answer = useAnswer(session.id, keyOf(file.path, file.archive), load);
  const slow = useSlow(answer.pending);
  if (answer.ready && answer.error)
    return (
      <section className="viewer">
        <header className="fileHead">
          <ExtractButtons file={file} extraction={extraction} />
          <h1>{fileName(file.path)}</h1>
        </header>
        <Unavailable fault={answer.error} file={file} />
      </section>
    );
  // The last file stays until the next can be shown, so that stepping through a list does not flicker.
  if (!answer.value || slow)
    return (
      <section className="viewer">
        <PreviewSkeleton />
      </section>
    );
  const { file: shown, about } = answer.value;
  const chosen = about.views.includes(view) ? view : about.views[0];
  const { View } = VIEWS[chosen];
  const size = about.parts.reduce((sum, part) => sum + part.size, 0);
  return (
    <section className="viewer" aria-label={fileName(shown.path)}>
      <header className="fileHead">
        <ExtractButtons file={shown} extraction={extraction} />
        <h1 title={shown.path}>{fileName(shown.path)}</h1>
        <p className="facts">
          <span>{about.class ?? t(KINDS[about.kind].label)}</span>
          <span className="factsOfView" ref={setSlot} />
          <span>{bytes(size)}</span>
          <Origin report={session.report} file={shown} about={about} act={act} />
        </p>
        {about.problem && <Problem fault={about.problem} file={shown.path} />}
        <LineTabs
          tabs={about.views.map((id) => ({ id, label: t(VIEWS[id].label) }))}
          active={chosen}
          onSelect={act.choose}
          ariaLabel={t("View")}
        />
      </header>
      <FactsSlot value={slot}>
        <div className="pane">
          <Guard of={keyOf(shown.path, shown.archive, chosen)} failed={(fault) => <Unavailable fault={fault} file={shown} />}>
            <View session={session.id} file={shown} about={about} act={act} />
          </Guard>
        </div>
      </FactsSlot>
    </section>
  );
}
