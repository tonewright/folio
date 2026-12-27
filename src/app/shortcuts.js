// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// What each key press does.

/** Whether a key press types a character that can begin a search. */
const isTyping = (e) => !e.ctrlKey && !e.metaKey && !e.altKey && e.key.length === 1 && e.key !== " ";

/**
 * Returns the command of a key press, or null if it is left to the page.
 *
 * `at` says where the press arrives: `blocked` while a menu, a dialog or a loading game takes the keys, `editing` in the
 * settings, `opened` with a game open, `listing` with only the list of files shown, `viewing` beside an open file,
 * `writing` in any text field and `inFind` in the one that finds files.
 */
export function shortcut(e, at) {
  if (e.isComposing || e.defaultPrevented) return null;
  const control = e.ctrlKey || e.metaKey;
  if (control && e.key.toLowerCase() === "k") return "palette";
  if (at.blocked) return null;
  if (at.editing) return !at.writing && isTyping(e) ? "findGame" : null;
  if (!at.opened) return null;
  if (e.key === "Escape") return "escape";
  if (control && e.key.toLowerCase() === "f") return at.viewing ? "findInFile" : "find";
  if (e.altKey) return { ArrowLeft: "back", ArrowRight: "forward" }[e.key] ?? null;
  if (at.inFind) return { Enter: "openFirst", ArrowDown: "enterList" }[e.key] ?? null;
  if (control && e.key.toLowerCase() === "a") return at.listing && !at.writing ? "markAll" : null;
  if (at.writing || control) return null;
  if (e.key === "/") return "find";
  if (at.viewing && e.key === "ArrowDown") return "next";
  if (at.viewing && e.key === "ArrowUp") return "previous";
  return isTyping(e) ? "type" : null;
}
