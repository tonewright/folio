// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect, useRef } from "react";
import "./menu.css";

const MOVES = { ArrowDown: 1, ArrowUp: -1 };

/**
 * A menu at a point of the window. `items` are `{ Icon, label, run }`, and `title` says what they act on. It calls `close`
 * once one is chosen, and for Escape or a click elsewhere.
 */
export function Menu({ x, y, label, title, items, close }) {
  const box = useRef();
  useLayoutEffect(() => {
    const element = box.current;
    element.showPopover();
    element.style.left = Math.max(0, Math.min(x, innerWidth - element.offsetWidth - 8)) + "px";
    element.style.top = Math.max(0, Math.min(y, innerHeight - element.offsetHeight - 8)) + "px";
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
      onKeyDown={press}
      onContextMenu={(e) => e.preventDefault()}
      onToggle={(e) => e.newState === "closed" && close()}
    >
      <p>{title}</p>
      {items.map(({ Icon, label, run }) => (
        <button
          key={label}
          type="button"
          role="menuitem"
          tabIndex={-1}
          onClick={() => {
            close();
            run();
          }}
        >
          <Icon size={16} />
          {label}
        </button>
      ))}
    </div>
  );
}
