// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef, useState } from "react";
import { BarButton, Capsule } from "@lumen/core";
import { keyOf, useSupply } from "../../backend/answer";
import { findBytes, readBytes } from "../../backend/backend";
import { faultOf } from "../../faults";
import { bytes as sizeText, reason, t } from "../../i18n";
import { IconChevronDown } from "../../icons";
import { FindField } from "../../parts/find-field";
import { Virtual } from "../../parts/virtual";
import { placeOf, runsOf, WIDTH } from "./hex";
import "./bytes.css";

const ROW = 21;
const PAGE = 4096;

/** The bytes of one part of a file beside what of them is readable. */
function Bytes({ session, file, part, size, tools }) {
  const supply = useSupply(session, { keep: 100 });
  const [range, setRange] = useState([0, 0]);
  const [text, setText] = useState("");
  const [found, setFound] = useState(null);
  const [message, setMessage] = useState("");
  const asked = useRef(0);
  const pages = [];
  for (let page = Math.floor((range[0] * WIDTH) / PAGE); page * PAGE < Math.min(range[1] * WIDTH, size); page++)
    pages.push(page);
  useEffect(() => {
    supply.want(pages, async ([page]) => [await readBytes(file, part, page * PAGE, PAGE)]);
  }, [pages.join()]);

  /** Goes to the next match, and from the last to the first. */
  async function find() {
    const turn = (asked.current += 1);
    const show = (found, message = "") => {
      if (turn !== asked.current) return;
      setFound(found);
      setMessage(message);
    };
    try {
      const next = found && (await findBytes(file, part, text, found[0] + 1));
      const match = next ?? (await findBytes(file, part, text, 0));
      show(match, match ? placeOf(match[0]) : t("No matches"));
    } catch (error) {
      show(null, reason(faultOf(error)));
    }
  }
  return (
    <>
      <div className="viewBar">
        <FindField
          label={t("Find text or bytes (0x1F 8B)")}
          value={text}
          onChange={(value) => {
            asked.current += 1;
            setText(value);
            setFound(null);
            setMessage("");
          }}
          onEnter={find}
        />
        <BarButton small label={t("Next match")} disabled={!text} onClick={find}>
          <IconChevronDown />
        </BarButton>
        <p role="status">{message || reason(supply.error)}</p>
        <span className="space" />
        {tools}
        <p>{sizeText(size)}</p>
      </div>
      <Virtual
        count={Math.ceil(size / WIDTH)}
        height={ROW}
        reveal={found ? Math.floor(found[0] / WIDTH) : -1}
        onRange={(first, last) => setRange([first, last])}
        className="hex"
      >
        {(i) => {
          const start = i * WIDTH;
          const page = supply.get(Math.floor(start / PAGE));
          const runs = runsOf(page?.subarray(start % PAGE, (start % PAGE) + WIDTH) ?? [], start, found);
          const column = (of) =>
            runs.map((run, i) => (
              <span key={i} data-sort={run.sort || undefined}>
                {run[of]}
              </span>
            ));
          return (
            <div key={i} className="hexLine">
              <span className="hexPlace">{placeOf(start)}</span>
              <span className="hexDigits">{column("hex")}</span>
              <span>{column("text")}</span>
            </div>
          );
        }}
      </Virtual>
    </>
  );
}

/** A whole file as its bytes. */
export function BytesView({ session, file, about }) {
  const [chosen, setPart] = useState(null);
  const { parts } = about;
  const at = Math.max(0, parts.findIndex((part) => part.name === chosen));
  const tools = parts.length > 1 && (
    <Capsule
      inset
      items={parts.map(({ name }) => ({ id: name, label: name }))}
      active={parts[at].name}
      onSelect={setPart}
      ariaLabel={t("Part of the asset")}
    />
  );
  return (
    <Bytes
      key={keyOf(file.path, file.archive, at)}
      session={session}
      file={file}
      // The first part is the file itself.
      part={at ? parts[at].name : ""}
      size={parts[at].size}
      tools={tools}
    />
  );
}
