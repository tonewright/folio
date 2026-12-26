// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What each key press does.

/** Whether a key press types a character that can begin a filter. */
const isTyping = (e) => !e.ctrlKey && !e.metaKey && !e.altKey && e.key.length === 1 && e.key !== " ";

/**
 * Returns the command of a key press, or null if it is left to the page.
 *
 * `at` says where the press arrives: `blocked` while a menu, a dialog or a loading game takes the keys, `editing` in the
 * settings, `opened` with a game open, `filterable` on a screen with a filter, `writing` in any text field and
 * `inFilter` in the filter's.
 */
export function shortcut(e, at) {
  if (e.isComposing || e.defaultPrevented) return null;
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") return "palette";
  if (at.blocked) return null;
  if (at.editing) return !at.writing && isTyping(e) ? "findGame" : null;
  if (!at.opened) return null;
  if (e.key === "Escape") return "escape";
  if (at.inFilter && e.key === "Enter") return "openFirst";
  if (at.inFilter && e.key === "ArrowDown") return "enterList";
  if (at.writing || !at.filterable) return null;
  if (e.key === "/" || (e.ctrlKey && e.key === "f")) return "filter";
  return isTyping(e) ? "type" : null;
}
