// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { describe } from "./describe";
import "./note.css";

/** Says for a moment what was added to the queue. */
export function Note({ session, added, show }) {
  const name = added.length === 1 ? describe(added[0], session).name : added.length;
  return (
    <div className="note" role="status">
      <span>{added.length ? t("# added to the queue", name) : t("Already in the queue")}</span>
      <button type="button" onClick={show}>
        {t("Show")}
      </button>
    </div>
  );
}
