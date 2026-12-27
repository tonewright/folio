// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The files of the list that are marked to be extracted together. Every function returns new marks.

/** `paths` are the marked files, or with `all` those of the whole list that are not. `last` is where one was marked last. */
export const NO_MARKS = { all: false, paths: new Set(), last: -1 };

export const isMarked = ({ all, paths }, path) => all !== paths.has(path);

/** Returns how many files of a list of `count` are marked. */
export const marked = ({ all, paths }, count) => (all ? count - paths.size : paths.size);

/** Marks the file at `path`, number `at` of the list, or takes its mark away. */
export function withToggled(marks, path, at) {
  const paths = new Set(marks.paths);
  if (!paths.delete(path)) paths.add(path);
  return { ...marks, paths, last: at };
}

/** Marks the files at `added`. */
export function withMarked(marks, added) {
  const paths = new Set(marks.paths);
  for (const path of added) marks.all ? paths.delete(path) : paths.add(path);
  return { ...marks, paths };
}

export const allMarked = ({ last }) => ({ all: true, paths: new Set(), last });
