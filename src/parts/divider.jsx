// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef } from "react";
import { t } from "../i18n";
import { store, stored } from "../storage";
import { stretched } from "./stretch";
import "./divider.css";

const STEP = 16;
const nameOf = (pane) => "--pane-" + pane;
const styles = document.documentElement.style;

/** The widths that a person gave to panes, by their names. A pane without one has that of its styles. */
let kept = stored("panes", {});
show(kept);

function show(widths) {
  for (const [pane, width] of Object.entries(widths)) if (width > 0) styles.setProperty(nameOf(pane), width + "px");
}
function keep(widths) {
  kept = { ...kept, ...widths };
  store("panes", kept);
}
function forget(pane) {
  styles.removeProperty(nameOf(pane));
  delete kept[pane];
  store("panes", kept);
}

const leastOf = (element) => parseFloat(getComputedStyle(element).minWidth) || 0;
/** The pane that a line sizes. */
const sizedBy = (line) => ("after" in line.dataset ? line.nextElementSibling : line.previousElementSibling);

/**
 * The line between two panes, which can be dragged or moved with the arrow keys. It stands beside the pane that it sizes,
 * which `label` names and whose styles take their width from `--pane-` and `pane`. With `after` that pane comes after it.
 * The room comes from the neighbour that `fills` selects, which takes what the others leave.
 */
export function Divider({ pane, label, fills, after = false }) {
  const line = useRef();
  /** Returns what `by` pixels to the right make of the widths, measured from how wide the panes are now. */
  function measure() {
    const row = line.current.parentElement;
    // A pane can be narrower than it was given where they do not all fit. Each is taken as it is, or the others would move.
    const lines = [...row.querySelectorAll(":scope > .divider")];
    const widths = Object.fromEntries(lines.map((line) => [line.dataset.pane, sizedBy(line).offsetWidth]).filter(([, width]) => width));
    const filler = row.querySelector(":scope > " + fills);
    const limits = { least: leastOf(sizedBy(line.current)), room: filler.offsetWidth - leastOf(filler) };
    return (by) => ({ ...widths, [pane]: stretched(widths[pane], after ? -by : by, limits) });
  }
  const tell = () => line.current.setAttribute("aria-valuenow", sizedBy(line.current).offsetWidth);
  function grab(e) {
    if (e.button !== 0) return;
    const { current } = line;
    const from = e.clientX;
    const widthsAt = measure();
    let widths = null;
    const held = new AbortController();
    const on = (name, work) => current.addEventListener(name, work, { signal: held.signal });
    current.setPointerCapture(e.pointerId);
    current.dataset.held = "";
    on("pointermove", (e) => show((widths = widthsAt(e.clientX - from))));
    // Also comes when the pointer is taken away.
    on("lostpointercapture", () => {
      held.abort();
      delete current.dataset.held;
      if (widths) keep(widths);
      tell();
    });
  }
  function press(e) {
    const by = { ArrowLeft: -STEP, ArrowRight: STEP }[e.key];
    if (e.altKey || e.ctrlKey || !(by || e.key === "Enter")) return;
    e.preventDefault();
    if (by) {
      const widths = measure()(by);
      show(widths);
      keep(widths);
    } else forget(pane);
    tell();
  }
  return (
    <div
      ref={line}
      className="divider"
      role="separator"
      aria-orientation="vertical"
      aria-label={t("Resize") + ": " + label}
      data-pane={pane}
      data-after={after ? "" : undefined}
      tabIndex={0}
      onFocus={tell}
      onPointerDown={grab}
      onDoubleClick={() => forget(pane)}
      onKeyDown={press}
    />
  );
}
