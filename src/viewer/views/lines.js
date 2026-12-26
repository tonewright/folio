// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The lines of a text file, and what is found in them.

/** The longest line shown as one. A longer one is cut into several, as a browser is slow to lay it out. */
const LONGEST = 1000;

/** The most matches that are looked for. */
export const MOST = 10_000;

/** Returns the lines of `text` as `{ number, text }`. The later pieces of a line that is cut have no number. */
export function linesOf(text) {
  const lines = [];
  text.split(/\r\n|\r|\n/).forEach((line, i) => {
    lines.push({ number: i + 1, text: line.slice(0, LONGEST) });
    for (let at = LONGEST; at < line.length; at += LONGEST) lines.push({ text: line.slice(at, at + LONGEST) });
  });
  return lines;
}

/** Returns `text` in lower case, unless that has another length, which would move what is found in it. */
function lowered(text) {
  const lower = text.toLowerCase();
  return lower.length === text.length ? lower : text;
}

/** Returns where `words` stand in either case, as `{ line, at }`, up to `most`. One may go on in the next piece of a line. */
export function findIn(lines, words, most = MOST) {
  const found = [];
  const sought = lowered(words);
  if (!sought) return found;
  for (let start = 0, end; start < lines.length; start = end) {
    end = start + 1;
    while (end < lines.length && !lines[end].number) end += 1;
    const whole = end === start + 1 ? lines[start].text : lines.slice(start, end).map(({ text }) => text).join("");
    const text = lowered(whole);
    for (let at = text.indexOf(sought); at >= 0; at = text.indexOf(sought, at + sought.length)) {
      found.push({ line: start + Math.floor(at / LONGEST), at: at % LONGEST });
      if (found.length === most) return found;
    }
  }
  return found;
}

/** Returns what to mark in each line for matches `length` long: its `{ from, to, match }`, `match` being a number in `found`. */
export function marksOf(found, length) {
  const marks = new Map();
  found.forEach(({ line, at }, match) => {
    for (let left = length; left > 0; line += 1, at = 0) {
      const to = Math.min(LONGEST, at + left);
      if (!marks.has(line)) marks.set(line, []);
      marks.get(line).push({ from: at, to, match });
      left -= to - at;
    }
  });
  return marks;
}

const JSON_TOKEN = /("(?:[^"\\]|\\.)*")(\s*:)?|\b(true|false|null)\b|-?\b\d[\d.eE+-]*/g;

/** Returns the pieces of a line as `[sort, text]`. `language` is a file's extension. */
export function piecesOf(line, language) {
  if (["json", "uplugin", "uproject"].includes(language)) {
    const pieces = [];
    let end = 0;
    for (const match of line.matchAll(JSON_TOKEN)) {
      const [whole, string, colon] = match;
      if (match.index > end) pieces.push(["", line.slice(end, match.index)]);
      pieces.push([string ? (colon ? "key" : "text") : "number", string ?? whole]);
      if (colon) pieces.push(["", colon]);
      end = match.index + whole.length;
    }
    if (end < line.length) pieces.push(["", line.slice(end)]);
    return pieces;
  }
  if (["ini", "cfg", "toml"].includes(language)) {
    if (/^\s*[;#]/.test(line)) return [["note", line]];
    if (/^\s*\[/.test(line)) return [["section", line]];
    const at = line.indexOf("=");
    if (at >= 0) return [["key", line.slice(0, at)], ["", "="], ["text", line.slice(at + 1)]];
  }
  return [["", line]];
}
