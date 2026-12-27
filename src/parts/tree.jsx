// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef, useState } from "react";
import { Skeleton } from "@lumen/core";
import { t } from "../i18n";
import { IconChevronRight } from "../icons";
import { treeMove } from "../state/tree";
import { Virtual } from "./virtual";
import "./tree.css";

const ROW = 27;

/**
 * A tree, from the rows that `rowsOf` returns. `children(node)` draws a node beside its arrow. `toggle(node)` opens or closes
 * one, `select(node)` is called for the one clicked, and `menu(event, node)` for a right click. The node with the key
 * `selected` is marked.
 */
export function Tree({ rows, label, selected, toggle, select, menu, onRange, children }) {
  const box = useRef();
  // The key of the row that has the focus, or had it last. A new selection takes its place.
  const [cursor, setCursor] = useState(null);
  const [[first, last], setRange] = useState([0, 0]);
  useEffect(() => setCursor(null), [selected]);
  const placeOf = (key) => (key === null || key === undefined ? -1 : rows.findIndex((row) => row.key === key));
  const marked = placeOf(selected);
  const focused = placeOf(cursor);
  const present = focused >= 0 ? focused : marked;
  // One row that is drawn can always be reached with Tab.
  let stop = Math.max(first, Math.min(present, last - 1));
  while (stop > first && !rows[stop]?.node) stop -= 1;
  // The row that the arrow keys move to may not be drawn until it is scrolled to.
  const moved = useRef(null);
  function focusMoved() {
    const element = moved.current && box.current.querySelector(`[data-at="${placeOf(moved.current)}"]`);
    if (!element) return;
    moved.current = null;
    element.focus();
  }
  useEffect(focusMoved);
  function press(e) {
    const at = Number(e.target.closest("[data-at]")?.dataset.at ?? -1);
    const move = at >= 0 && !e.altKey && !e.ctrlKey && treeMove(rows, at, e.key);
    if (!move) return;
    e.preventDefault();
    if (move.toggle) toggle(move.toggle);
    else {
      moved.current = rows[move.to].key;
      setCursor(moved.current);
    }
  }
  return (
    <Virtual
      count={rows.length}
      height={ROW}
      reveal={present}
      scroller={box}
      onRange={(first, last) => {
        setRange([first, last]);
        onRange?.(first, last);
      }}
      className="tree"
      role="tree"
      aria-label={label}
      onKeyDown={press}
    >
      {(i) => {
        const { key, node, level, open } = rows[i];
        const indent = { paddingLeft: 6 + level * 14, "--level": level };
        if (!node)
          return (
            <div key={key} className="branch" style={indent}>
              <Skeleton width="45%" />
            </div>
          );
        return (
          <div
            key={key}
            role="treeitem"
            data-at={i}
            aria-level={level + 1}
            aria-expanded={node.nested ? open : undefined}
            aria-selected={i === marked}
            tabIndex={i === stop ? 0 : -1}
            className="branch lm-bed lm-bed--row"
            style={indent}
            onFocus={(e) => e.target === e.currentTarget && setCursor(key)}
            onClick={() => select(node)}
            onContextMenu={(e) => menu?.(e, node)}
            onKeyDown={(e) => {
              if (e.target !== e.currentTarget || (e.key !== "Enter" && e.key !== " ")) return;
              e.preventDefault();
              select(node);
            }}
          >
            {node.nested ? (
              <span
                className="twist"
                title={t(open ? "Close" : "Open")}
                onClick={(e) => {
                  e.stopPropagation();
                  toggle(node);
                }}
              >
                <IconChevronRight size={14} />
              </span>
            ) : (
              <span className="twist" />
            )}
            {children(node)}
          </div>
        );
      }}
    </Virtual>
  );
}
