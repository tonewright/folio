// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { IconArchive, IconHistory, IconLibrary, IconPlus, IconSettings } from "../icons";
import "./rail.css";

/** The screens, down the left edge. */
export function Rail({ screen, session, act }) {
  const { active, report, busy } = session;
  const button = (label, Icon, screens, enabled, onClick) => (
    <button
      className="lm-bed railbtn"
      title={label}
      aria-label={label}
      aria-pressed={screens.includes(screen)}
      disabled={!enabled || busy}
      onClick={onClick}
    >
      <Icon size={19} />
    </button>
  );
  return (
    <nav className="rail">
      {button(t("Library"), IconLibrary, ["library", "detail"], true, () => act.show("library"))}
      {button(t("Archives"), IconArchive, ["report"], report, () => act.show("report"))}
      {button(t("Recent assets"), IconHistory, ["recent"], report, () => act.show("recent"))}
      <span className="space" />
      {button(t("Add game"), IconPlus, ["new"], active, () => act.showSettings("new"))}
      {button(t("Settings"), IconSettings, ["settings"], active, () => act.showSettings())}
    </nav>
  );
}
