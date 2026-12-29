// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { IconExtract, IconFolder, IconHistory, IconPlus, IconSettings } from "../icons";
import { paceOf } from "../state/queue";
import "./rail.css";

/** How far the extraction that runs is, around its button, or how many things wait in the queue. */
function QueueMark({ waiting, run, running }) {
  if (!running) return waiting.length > 0 && <span className="badge">{waiting.length > 99 ? "99+" : waiting.length}</span>;
  return (
    <svg className="ring" viewBox="0 0 40 40" aria-hidden="true">
      <circle cx="20" cy="20" r="18.5" />
      <circle cx="20" cy="20" r="18.5" pathLength="1" strokeDasharray={paceOf(run).part + " 1"} />
    </svg>
  );
}

/** The screens, down the left edge. */
export function Rail({ screen, session, extraction, act }) {
  const { report, busy } = session;
  const button = (label, Icon, names, enabled, onClick, mark) => (
    <button
      className="lm-bed railbtn"
      title={label}
      aria-label={label}
      aria-pressed={names.split(" ").includes(screen)}
      disabled={!enabled || busy}
      onClick={onClick}
    >
      <Icon size={19} />
      {mark}
    </button>
  );
  return (
    <nav className="rail">
      {button(t("Browse"), IconFolder, "browse", true, () => act.show("browse"))}
      {button(t("Recent files"), IconHistory, "recent", report, () => act.show("recent"))}
      {button(t("Queue"), IconExtract, "queue", report, () => act.show("queue"), <QueueMark {...extraction} />)}
      <span className="space" />
      {button(t("Add game"), IconPlus, "new", true, () => act.showSettings("new"))}
      {button(t("Settings"), IconSettings, "settings plugins", true, () => act.showSettings())}
    </nav>
  );
}
