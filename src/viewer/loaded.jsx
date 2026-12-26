// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { createContext, useContext } from "react";
import { createPortal } from "react-dom";
import { keyOf, useAnswer, useDelayed } from "../backend/answer";
import { diagnostic, t } from "../i18n";
import { Notice } from "../parts/notice";
import { PreviewSkeleton } from "./skeleton";

/** How long the last thing shown stays while the next one loads. */
export const PATIENCE = 180;

const Slot = createContext(null);
export const FactsSlot = Slot.Provider;

/** What a view adds to the line below the file's name. */
export function Facts({ children }) {
  const slot = useContext(Slot);
  return slot && createPortal(children, slot);
}

/** Shows what `load(file)` returns as `children(value)`. The last value stays until the next arrives or that takes long. */
export function Loaded({ session, file, load, children }) {
  const answer = useAnswer(session, keyOf(file.path, file.archive), () => load(file));
  const slow = useDelayed(answer.pending, PATIENCE);
  if (answer.ready && answer.error) return <Notice title={t("Preview unavailable")} hint={diagnostic(answer.error)} />;
  if (answer.value === undefined || slow) return <PreviewSkeleton />;
  return children(answer.value);
}
