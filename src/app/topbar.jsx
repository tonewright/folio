// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { BarButton, Kbd, Select, Trail } from "@lumen/core";
import { t } from "../i18n";
import { IconArrowLeft, IconArrowRight, IconGrid, IconList } from "../icons";
import { FindField } from "../parts/find-field";
import { isEditing, trailOf } from "../state/browser";
import { store } from "../storage";
import "./topbar.css";

const BackButton = ({ onClick, disabled }) => (
  <BarButton label={t("Back")} title={t("Back") + " (Alt+←)"} disabled={disabled} onClick={onClick}>
    <IconArrowLeft />
  </BarButton>
);

/** The game or the archive, then each folder down to the one shown or to that of the open file. */
function Folders({ place, session, act }) {
  const { archive } = place;
  const root =
    archive === null ? session.active.name : session.report.archives.find((row) => row.archive === archive)?.name;
  return <Trail parts={trailOf(place, root)} onSelect={(folder) => act.enter(archive, folder)} ariaLabel={t("Folder")} moreLabel={t("More folders")} />;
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

/** The bar over every screen. `children` stand at its end while a game is open. */
export function TopBar({ view, act, session, field, children }) {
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
          <Folders place={place} session={session} act={act} />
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
          options={games.map((game) => ({ value: game.id, label: game.name }))}
          value={active.id}
          onChange={(id) => session.mount(games.find((game) => game.id === id))}
        />
      )}
      {report && !editing && children}
    </header>
  );
}
