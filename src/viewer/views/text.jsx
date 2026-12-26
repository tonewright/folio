// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useCallback, useDeferredValue, useMemo, useRef, useState } from "react";
import { BarButton } from "@lumen/core";
import { keyOf } from "../../backend/answer";
import { readText } from "../../backend/backend";
import { count, t } from "../../i18n";
import { IconCheck, IconChevronDown, IconChevronUp, IconCopy } from "../../icons";
import { FindField } from "../../parts/find-field";
import { Virtual } from "../../parts/virtual";
import { extensionOf } from "../../paths";
import { Loaded } from "../loaded";
import { findIn, linesOf, marksOf, MOST, piecesOf } from "./lines";
import "./text.css";

const ROW = 20;

/** The pieces of a line, or while it holds matches the line with those marked. `show` gets the mark of the `present` one. */
function Line({ text, language, marks, present, show }) {
  if (marks) {
    let end = 0;
    const parts = marks.flatMap(({ from, to, match }) => {
      const before = text.slice(end, from);
      end = to;
      const isPresent = match === present;
      return [
        before,
        <mark key={match} data-at={isPresent || undefined} ref={isPresent ? show : undefined}>
          {text.slice(from, to)}
        </mark>,
      ];
    });
    return [...parts, text.slice(end)];
  }
  return piecesOf(text, language).map(([sort, piece], i) => (
    <span key={i} data-sort={sort || undefined}>
      {piece}
    </span>
  ));
}

function Text({ text, encoding, language }) {
  const lines = useMemo(() => linesOf(text), [text]);
  const [typed, setTyped] = useState("");
  const words = useDeferredValue(typed);
  const [turn, setTurn] = useState(0);
  const [copied, setCopied] = useState(false);
  const found = useMemo(() => findIn(lines, words), [lines, words]);
  const index = found.length ? ((turn % found.length) + found.length) % found.length : -1;
  const marks = useMemo(() => marksOf(found, words.length), [found, words]);
  // Each match is scrolled to once, when it is first drawn, so that the person can then scroll away.
  const shown = useRef();
  const show = useCallback(
    (mark) => {
      const name = keyOf(words, index);
      if (!mark || shown.current === name) return;
      shown.current = name;
      mark.scrollIntoView({ block: "nearest", inline: "nearest" });
    },
    [words, index],
  );
  const step = (by) => setTurn(index + by);
  return (
    <>
      <div className="viewBar">
        <FindField
          label={t("Find in file")}
          value={typed}
          onChange={(value) => {
            setTyped(value);
            setTurn(0);
          }}
          onEnter={(back) => step(back ? -1 : 1)}
        />
        {words && (
          <>
            <BarButton small label={t("Previous match")} disabled={!found.length} onClick={() => step(-1)}>
              <IconChevronUp />
            </BarButton>
            <BarButton small label={t("Next match")} disabled={!found.length} onClick={() => step(1)}>
              <IconChevronDown />
            </BarButton>
            <p>{found.length ? `${count(index + 1)} / ${count(found.length)}${found.length === MOST ? "+" : ""}` : t("No matches")}</p>
          </>
        )}
        <span className="space" />
        <p>
          {encoding} · {t("Lines")} {count(lines.findLast((line) => line.number).number)}
        </p>
        <BarButton
          small
          label={t("Copy all")}
          onClick={() => navigator.clipboard.writeText(text).then(() => setCopied(true))}
        >
          {copied ? <IconCheck /> : <IconCopy />}
        </BarButton>
      </div>
      <Virtual count={lines.length} height={ROW} reveal={found[index]?.line} className="textLines">
        {(i) => (
          <div key={i} className="textLine">
            <span className="lineNumber">{lines[i].number}</span>
            <Line text={lines[i].text} language={language} marks={marks.get(i)} present={index} show={show} />
          </div>
        )}
      </Virtual>
    </>
  );
}

/** A whole text file. */
export const TextView = ({ session, file }) => (
  <Loaded session={session} file={file} load={async (file) => ({ ...(await readText(file)), file })}>
    {({ file, text, encoding }) => (
      <Text key={keyOf(file.path, file.archive)} text={text} encoding={encoding} language={extensionOf(file.path)} />
    )}
  </Loaded>
);
