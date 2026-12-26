// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { getCurrentWindow } from "@tauri-apps/api/window";
import { t } from "../i18n";
import { IconClose, IconMaximize, IconMinimize } from "../icons";
import "./frame.css";

const appWindow = getCurrentWindow();

/** The window: a title strip that shows when the pointer reaches the top edge, and the app over it. */
export function Frame({ children }) {
  return (
    <>
      <div className="strip" data-tauri-drag-region>
        <b>FOLIO</b>
        <button aria-label={t("Minimize")} onClick={() => appWindow.minimize()}>
          <IconMinimize size={14} />
        </button>
        <button aria-label={t("Maximize or restore")} onClick={() => appWindow.toggleMaximize()}>
          <IconMaximize size={12} />
        </button>
        <button aria-label={t("Close Folio")} onClick={() => appWindow.close()}>
          <IconClose size={15} />
        </button>
      </div>
      <div className="front">{children}</div>
    </>
  );
}
