// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef, useState } from "react";
import { Skeleton } from "@lumen/core";
import { keyOf, usePages } from "../../backend/answer";
import { readRows, readTable } from "../../backend/backend";
import { count, diagnostic, t } from "../../i18n";
import { FindField } from "../../parts/find-field";
import { Notice } from "../../parts/notice";
import { Virtual } from "../../parts/virtual";
import { Loaded } from "../loaded";
import { Value } from "./value";
import "./table.css";

const ROW = 29;
const HEAD = 32;
const TYPING_DELAY = 120;
// The narrowest and the widest that a column starts, in characters.
const [LEAST, MOST] = [6, 34];

/** Returns the width of each column, the names of the rows first, for the longest of what it starts with. */
function widthsOf(columns, rows) {
  const longest = (texts) => Math.min(MOST, Math.max(LEAST, ...texts.map((text) => text.length)));
  const cells = columns.map((name, i) => longest([name, ...rows.map((row) => row.cells[i]?.value ?? "")]));
  return [longest(rows.map((row) => row.name)), ...cells].map((width) => `calc(${width}ch + 28px)`).join(" ");
}

function Table({ session, file, table, act }) {
  const { columns } = table;
  const [text, setText] = useState("");
  const words = text.trim();
  const load = (offset, limit) => readRows(file, words, offset, limit);
  const rows = usePages(session, keyOf(file.path, file.archive, words), load, words ? TYPING_DELAY : 0);
  // The columns keep their widths while the rows are narrowed.
  const widths = useRef();
  if (rows.count) {
    const first = Array.from({ length: Math.min(rows.count, 100) }, (_, i) => rows.item(i));
    widths.current ??= widthsOf(columns, first.filter(Boolean));
  }
  const style = { gridTemplateColumns: widths.current };
  function content() {
    if (rows.ready && rows.error) return <Notice title={t("Preview unavailable")} hint={diagnostic(rows.error)} />;
    if (rows.ready && !rows.count) return words && <Notice title={t("No matches")} hint={t("Try other words.")} />;
    return (
      <Virtual
        key={rows.key}
        className="table"
        role="table"
        aria-rowcount={rows.count}
        count={rows.count}
        height={ROW}
        headHeight={HEAD}
        onRange={rows.see}
        head={
          <div className="tableHead" role="row" style={style}>
            {[t("Row"), ...columns].map((name, i) => (
              <span key={i} role="columnheader" title={name}>
                {name}
              </span>
            ))}
          </div>
        }
      >
        {(i) => {
          const row = rows.item(i);
          return (
            <div key={i} className="tableRow" role="row" style={style}>
              <span role="rowheader">{row ? row.name : <Skeleton width="60%" />}</span>
              {row?.cells.map((cell, i) => (
                <span key={i} role="cell">
                  {cell && <Value node={cell} act={act} />}
                </span>
              ))}
            </div>
          );
        }}
      </Virtual>
    );
  }
  return (
    <>
      <div className="viewBar">
        <FindField label={t("Filter rows")} value={text} onChange={setText} />
        <span className="space" />
        <p>
          {t("Rows")} {count(words && rows.ready ? rows.count : table.count)} · {t("Columns")} {count(columns.length)}
        </p>
      </div>
      {content()}
    </>
  );
}

/** A data table as a grid of its rows. */
export const TableView = ({ session, file, act }) => (
  <Loaded session={session} file={file} load={async (file) => ({ ...(await readTable(file)), file })}>
    {(table) => (
      <Table
        key={keyOf(table.file.path, table.file.archive)}
        session={session}
        file={table.file}
        table={table}
        act={act}
      />
    )}
  </Loaded>
);
