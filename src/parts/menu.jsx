// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect, useRef } from "react";
import { IconCheck } from "../icons";
import "./menu.css";

const MOVES = { ArrowDown: 1, ArrowUp: -1 };

/**
 * A menu at a point of the window, or `under` the box of a button, from which it slides out. `items` are
 * `{ Icon, label, run }`, and `title` says what they act on. One that is `on` has a tick, and one that is `apart` a line above
 * it. The menu calls `close` once one is chosen, and for Escape or a click elsewhere.
 */
export function Menu({ x, y, under, label, title, items, close }) {
  const box = useRef();
  useLayoutEffect(() => {
    const element = box.current;
    element.showPopover();
    const [left, top] = under ? [under.right - element.offsetWidth, under.bottom + 6] : [x, y];
    element.style.left = Math.max(0, Math.min(left, innerWidth - element.offsetWidth - 8)) + "px";
    element.style.top = Math.max(0, Math.min(top, innerHeight - element.offsetHeight - 8)) + "px";
    element.querySelector("button").focus();
  }, []);
  function press(e) {
    const buttons = [...box.current.querySelectorAll("button")];
    const by = MOVES[e.key];
    if (by) buttons.at((buttons.indexOf(document.activeElement) + by) % buttons.length).focus();
    else if (e.key === "Tab") close();
    else return;
    e.preventDefault();
  }
  return (
    <div
      ref={box}
      popover="auto"
      role="menu"
      aria-label={label}
      className="menu"
      data-under={under ? "" : undefined}
      onKeyDown={press}
      onContextMenu={(e) => e.preventDefault()}
      onToggle={(e) => e.newState === "closed" && close()}
    >
      <p>{title}</p>
      {items.map(({ Icon, label, run, on, apart, key = label }) => (
        <button
          key={key}
          type="button"
          role={on === undefined ? "menuitem" : "menuitemcheckbox"}
          aria-checked={on}
          data-apart={apart || undefined}
          tabIndex={-1}
          onClick={() => {
            close();
            run();
          }}
        >
          <Icon size={16} />
          <span>{label}</span>
          {on && <IconCheck size={16} />}
        </button>
      ))}
    </div>
  );
}
