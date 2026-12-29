// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useMemo } from "react";
import { Button } from "@lumen/core";
import { bytes, t } from "../i18n";
import { marked } from "../state/marks";
import { markedEntries } from "../state/queue";
import { useAmounts } from "./amounts";
import "./marks-bar.css";

/** Marks can follow each other quickly, and measuring a whole game takes every core for a moment. */
const MARKING = 150;

/** What can be done with the marked files of the list that `query` found, which holds `count`. */
export function MarksBar({ session, marks, query, count, act, extraction }) {
  const entries = useMemo(() => markedEntries(marks, query), [marks, JSON.stringify(query)]);
  const { total } = useAmounts(session.id, entries, MARKING);
  return (
    <div className="marksBar">
      <b>{t("# selected", marked(marks, count))}</b>
      <small>{total && bytes(total.bytes)}</small>
      <span className="space" />
      <Button onClick={act.unmark}>{t("Deselect")}</Button>
      <Button
        onClick={() => {
          extraction.add(entries);
          act.unmark();
        }}
      >
        {t("Add to queue")}
      </Button>
      <Button variant="accent" onClick={() => extraction.ask(entries, act.unmark)}>
        {t("Extract")}
      </Button>
    </div>
  );
}
