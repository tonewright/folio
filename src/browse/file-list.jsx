// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect, useRef, useState } from "react";
import { Skeleton } from "@lumen/core";
import { KINDS } from "../files/kinds";
import { Thumbnail, useThumbnails } from "../files/thumbnail";
import { t } from "../i18n";
import { IconCheck, IconExtract } from "../icons";
import { Virtual } from "../parts/virtual";
import { assetName, fileName, folderName } from "../paths";
import { sameFile } from "../state/browser";
import { fileEntry } from "../state/queue";
import "../files/list.css";
import "./file-list.css";

const ROW = 48;
// The least width of a tile, and what stands below its picture.
const TILE = 132;
const CAPTION = 50;

/** Returns the width of the element that `box` refers to. */
function useWidth(box) {
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const watch = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
    watch.observe(box.current);
    return () => watch.disconnect();
  }, []);
  return width;
}

/** Says where a file is below `folder`, or what it is if it lies directly in it. */
function hintOf(path, folder, item) {
  const below = folderName(path).slice(folder.length, -1);
  return below || (item ? t(KINDS[item.kind].label) : fileName(path).split(".").pop());
}

/**
 * Files to choose from: `count` of them, of which `fileAt(i)` returns one once it has arrived. `see` is told which show.
 * `open` is the one that is open, at number `at` if it is among them. `menu(event, file)` answers a right click, and `queued`
 * holds the keys of what is in the queue.
 *
 * With `marks`, files can be marked: `any` says whether some are and `has(file)` whether one is, `toggle(file, i)` marks one or
 * takes its mark away, and `to(i)` marks every file from the last one marked.
 */
export function FileList({ session, count, fileAt, see, folder = "", open, at = -1, grid, pick, menu, queued, marks, scroller }) {
  const box = useRef();
  const width = useWidth(box);
  const columns = grid ? Math.max(1, Math.floor(width / TILE)) : 1;
  const height = grid ? Math.floor(width / columns) + CAPTION : ROW;
  const [range, setRange] = useState([0, 0]);
  // Once the file closes, the list still shows where it is.
  const last = useRef(-1);
  if (at >= 0) last.current = at;
  const shown = [];
  for (let i = range[0]; i < Math.min(range[1], count); i++) if (fileAt(i)) shown.push(fileAt(i));
  const thumbnail = useThumbnails(session, shown);

  function entry(i) {
    const file = fileAt(i);
    if (!file)
      return (
        <div key={i} className={grid ? "tile" : "entryRow"} aria-hidden="true">
          <Skeleton width={grid ? "100%" : 36} height={grid ? "auto" : 36} />
          <Skeleton width="60%" />
        </div>
      );
    const item = thumbnail(file);
    const marked = marks?.has(file);
    function click(e) {
      if (marks && e.shiftKey) marks.to(i);
      else if (marks && (e.ctrlKey || e.metaKey || e.target.closest(".mark"))) marks.toggle(file, i);
      else pick(file);
    }
    return (
      <button
        key={i}
        type="button"
        className={grid ? "tile lm-bed lm-bed--row" : "entryRow lm-bed lm-bed--row"}
        title={file.path}
        aria-current={sameFile(file, open) || undefined}
        aria-pressed={marks && marks.any ? marked : undefined}
        onClick={click}
        onContextMenu={(e) => menu(e, file)}
        onKeyDown={(e) => {
          if (!marks || e.key !== " ") return;
          e.preventDefault();
          marks.toggle(file, i);
        }}
      >
        <Thumbnail item={item} />
        {marks && (
          <span className="mark" title={t("Select")}>
            <IconCheck size={13} />
          </span>
        )}
        {queued.has(fileEntry(file).key) && (
          <span className="queued" title={t("In the queue")}>
            <IconExtract size={12} />
          </span>
        )}
        <span className="entryName">
          {assetName(file.path)}
          <small>{hintOf(file.path, folder, item)}</small>
        </span>
      </button>
    );
  }
  return (
    <div className="fileList" data-marking={marks?.any || undefined} ref={box}>
      {width > 0 && (
        <Virtual
          key={grid ? "grid" : "list"}
          count={Math.ceil(count / columns)}
          height={height}
          reveal={last.current < 0 ? -1 : Math.floor(last.current / columns)}
          scroller={scroller}
          onRange={(first, last) => {
            setRange((old) => (old[0] === first * columns && old[1] === last * columns ? old : [first * columns, last * columns]));
            see?.(first * columns, last * columns);
          }}
        >
          {(row) =>
            grid ? (
              <div key={row} className="tiles" style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}>
                {Array.from({ length: Math.min(columns, count - row * columns) }, (_, i) => entry(row * columns + i))}
              </div>
            ) : (
              entry(row)
            )
          }
        </Virtual>
      )}
    </div>
  );
}
