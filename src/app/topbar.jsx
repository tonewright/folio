// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { BarButton, Kbd, Select } from "@lumen/core";
import { gameName, t } from "../i18n";
import { IconArrowLeft, IconArrowRight, IconGrid, IconList } from "../icons";
import { FindField } from "../parts/find-field";
import { folderName } from "../paths";
import { isEditing } from "../state/browser";
import { store } from "../storage";
import "./topbar.css";

const BackButton = ({ onClick, disabled }) => (
  <BarButton label={t("Back")} title={t("Back") + " (Alt+←)"} disabled={disabled} onClick={onClick}>
    <IconArrowLeft />
  </BarButton>
);

/** The game or the archive, then each folder down to the one shown or to that of the open file. */
function Crumbs({ place, session, act }) {
  const { archive, file } = place;
  const root =
    archive === null ? gameName(session.active) : session.report.archives.find((row) => row.archive === archive)?.name;
  const parts = (file ? folderName(file.path) : place.text ? "" : place.folder).split("/").slice(0, -1);
  const crumbs = [root, ...parts].map((name, i) => ({ name, folder: parts.slice(0, i).map((part) => part + "/").join("") }));
  return (
    <nav className="crumbs" aria-label={t("Folder")}>
      {crumbs.map(({ name, folder }, i) => (
        <span key={i}>
          {i > 0 && <i>/</i>}
          <button type="button" title={folder || name} onClick={() => act.enter(archive, folder)}>
            {name}
          </button>
        </span>
      ))}
    </nav>
  );
}

function LayoutButton({ grid, act }) {
  const toggle = () => {
    act.setGrid(!grid);
    store("grid", !grid);
  };
  return (
    <BarButton label={grid ? t("List view") : t("Grid view")} onClick={toggle}>
      {grid ? <IconList /> : <IconGrid />}
    </BarButton>
  );
}

/** The names of the screens that have no trail. */
const titleOf = (screen) => ({ recent: t("Recent files"), queue: t("Queue") })[screen] ?? t("Browse");

/** The bar over every screen. */
export function TopBar({ view, act, session, field }) {
  const { report, games, active, busy } = session;
  const { screen, place } = view;
  const editing = isEditing(view);
  const browsing = screen === "browse" && !!report;
  return (
    <header className="top" data-tauri-drag-region>
      {browsing ? (
        <>
          <BackButton disabled={!view.past.length} onClick={act.back} />
          <BarButton
            label={t("Forward")}
            title={t("Forward") + " (Alt+→)"}
            disabled={!view.future.length}
            onClick={act.forward}
          >
            <IconArrowRight />
          </BarButton>
          <Crumbs place={place} session={session} act={act} />
        </>
      ) : (
        <>
          {editing && <BackButton onClick={act.leaveSettings} />}
          <h2>{editing ? t("Settings") : titleOf(screen)}</h2>
        </>
      )}
      <span className="space" data-tauri-drag-region />
      {report && !editing && screen !== "queue" && !(browsing && place.file) && <LayoutButton grid={view.grid} act={act} />}
      {report && !editing && (
        <FindField
          input={field}
          label={place.archive === null ? t("Find in all files") : t("Find in this archive")}
          value={place.text}
          onChange={act.find}
          end={<Kbd>/</Kbd>}
        />
      )}
      {active && !editing && (
        <Select
          ariaLabel={t("Game profile")}
          className="profilePicker"
          disabled={busy}
          options={games.map((game) => ({ value: game.id, label: gameName(game) }))}
          value={active.id}
          onChange={(id) => session.mount(games.find((game) => game.id === id))}
        />
      )}
    </header>
  );
}
