// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { createContext, useContext } from "react";
import { createPortal } from "react-dom";
import { keyOf, useAnswer, useSlow } from "../backend/answer";
import { PreviewSkeleton } from "./skeleton";
import { Unavailable } from "./unavailable";

const Slot = createContext(null);
export const FactsSlot = Slot.Provider;

/** What a view adds to the line below the file's name. */
export function Facts({ children }) {
  const slot = useContext(Slot);
  return slot && createPortal(children, slot);
}

/**
 * Shows what `load(file)` returns as `children(value, file)`. The last value stays, with the file it is of, until the next
 * arrives or that takes long.
 */
export function Loaded({ session, file, load, children }) {
  const answer = useAnswer(session, keyOf(file.path, file.archive), async () => ({ file, value: await load(file) }));
  const slow = useSlow(answer.pending);
  if (answer.ready && answer.error) return <Unavailable fault={answer.error} file={file} />;
  if (!answer.value || slow) return <PreviewSkeleton />;
  return children(answer.value.value, answer.value.file);
}
