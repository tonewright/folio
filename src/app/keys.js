// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect } from "react";
import { isEditing, queryOf } from "../state/browser";
import { shortcut } from "./shortcuts";

/**
 * Does what each key press asks for. `files` is the list shown, with the open file at `at`. `field` and `scroller` are refs to
 * the field that finds files and to the list. `blocked` says that something over the screen takes the keys.
 */
export function useKeys({ view, act, files, at, field, scroller, opened, blocked, togglePalette }) {
  const { place } = view;
  const { archive } = queryOf(place);
  const browsing = view.screen === "browse";

  function focusFind(typed) {
    if (typed) act.find(place.text + typed);
    requestAnimationFrame(() => {
      const input = field.current;
      input?.focus();
      input?.setSelectionRange(input.value.length, input.value.length);
    });
  }
  /** Opens the file `by` places after the open one. */
  function step(by) {
    const path = at < 0 ? undefined : files.item(at + by);
    if (path) act.step({ path, archive });
  }
  const commands = {
    palette() {
      document.querySelector('.lm-select[aria-expanded="true"]')?.click();
      togglePalette();
    },
    findGame(key) {
      document.querySelector(".profiles input")?.focus();
      // Unlike setting the value, this sends the input event that React listens for.
      document.execCommand("insertText", false, key);
    },
    escape: act.escape,
    back: act.back,
    forward: act.forward,
    next: () => step(1),
    previous: () => step(-1),
    openFirst() {
      files.whenReady((list) => {
        const path = list?.items[0];
        if (path) act.pickFrom(place, { path, archive });
      });
    },
    enterList: () => scroller.current?.querySelector("button")?.focus(),
    find: () => focusFind(),
    findInFile() {
      const input = document.querySelector(".viewBar input") ?? field.current;
      input?.focus();
      input?.select();
    },
    type: focusFind,
    markAll: () => files.ready && files.count > 0 && act.markAll(),
  };
  useEffect(() => {
    function press(e) {
      const inPicker = e.target.closest?.(".lm-picker") && !e.ctrlKey && e.key !== "Escape";
      const command = shortcut(e, {
        blocked: blocked || inPicker || !!document.querySelector(".lm-picker__menu, .lm-popover, .menu"),
        editing: isEditing(view),
        opened,
        listing: browsing && !place.file,
        viewing: browsing && !!place.file,
        writing: !!e.target.matches?.("input,textarea,[contenteditable=true]"),
        inFind: !!field.current && e.target === field.current,
      });
      if (!command) return;
      e.preventDefault();
      if (command === "type" || command === "findGame") commands[command](e.key);
      else commands[command]();
    }
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  });
}
