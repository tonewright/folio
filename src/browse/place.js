// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { keyOf, useAnswer } from "../backend/answer";
import { findPlace } from "../backend/backend";

/** Returns the place of `file` in the list `files` that `query` found, or -1. Only one that has not arrived is asked for. */
export function usePlace(session, files, query, file) {
  const at = file && files.ready ? files.find((path) => path === file.path) : -1;
  const key = file && files.ready && files.count && at < 0 ? keyOf(files.key, file.path) : null;
  const { ready, value } = useAnswer(session, key, () => findPlace(query, file.path));
  return ready ? (value ?? -1) : at;
}
