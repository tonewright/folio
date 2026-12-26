// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { BarButton, Button, Capsule, Kbd, Select } from "@lumen/core";
import { count, gameName, t } from "../i18n";
import {
  IconArrowLeft,
  IconArrowRight,
  IconClose,
  IconFileSliders,
  IconGrid,
  IconList,
  IconLock,
  IconSearch,
} from "../icons";
import { filterOf, isEditing, isFilterable } from "../state/browser";
import { store } from "../storage";
import "./topbar.css";

const title = (screen) =>
  ({ library: t("Library"), recent: t("Recent assets"), report: t("Archives") })[screen] ?? t("Settings");

const BackButton = ({ onClick }) => (
  <BarButton label={t("Back")} onClick={onClick}>
    <IconArrowLeft />
  </BarButton>
);

function Trail({ view, act }) {
  return (
    <>
      <BackButton onClick={act.back} />
      <BarButton label={t("Forward")} disabled={!view.future.length} onClick={act.forward}>
        <IconArrowRight />
      </BarButton>
      <span className="crumb" title={view.path}>
        {view.path}
      </span>
    </>
  );
}

function FilterField({ field, value, act }) {
  return (
    <div className="lm-field search">
      <IconSearch />
      <input
        aria-label={t("Filter results")}
        type="search"
        ref={field}
        value={value}
        onChange={(e) => act.filter(e.target.value)}
        placeholder={t("Filter results")}
      />
      <BarButton label={t("Clear filter")} onClick={act.clearFilter}>
        <IconClose />
      </BarButton>
    </div>
  );
}

function FileTypes({ packages, act }) {
  return (
    <Capsule
      items={[
        { id: "packages", label: t("Packages") },
        { id: "all", label: t("All files") },
      ]}
      active={packages ? "packages" : "all"}
      onSelect={(id) => act.showPackages(id === "packages")}
      ariaLabel={t("File types")}
    />
  );
}

function LayoutButton({ grid, act }) {
  const label = grid ? t("List view") : t("Grid view");
  const toggle = () => {
    act.setGrid(!grid);
    store("grid", !grid);
  };
  return (
    <BarButton label={label} title={label} onClick={toggle}>
      {grid ? <IconList /> : <IconGrid />}
    </BarButton>
  );
}

/** The bar over every screen. `total` is how many files the screen lists, where that is known. */
export function TopBar({ view, act, session, total, field, showPalette, inspect, setInspect }) {
  const { report, games, active, busy } = session;
  const library = view.screen === "library" && !!report;
  const detail = view.screen === "detail";
  const editing = isEditing(view);
  const listed = report && (library || view.screen === "recent") && total !== undefined;
  const filter = filterOf(view);
  const filtering = view.filtering || filter !== "";
  return (
    <header className="top" data-tauri-drag-region>
      {detail ? (
        <Trail view={view} act={act} />
      ) : (
        <>
          {editing && <BackButton onClick={act.leaveSettings} />}
          <h2>
            {title(view.screen)} {listed && <small>{count(total)}</small>}
          </h2>
        </>
      )}
      {library && <FileTypes packages={view.packages} act={act} />}
      <span className="space" data-tauri-drag-region />
      {report && isFilterable(view) && filtering && <FilterField field={field} value={filter} act={act} />}
      {library && !filtering && report.locked > 0 && (
        <Button size="sm" leading={<IconLock />} onClick={() => act.show("report")}>
          {t("Locked")} {count(report.locked)}
        </Button>
      )}
      {library && <LayoutButton grid={view.grid} act={act} />}
      <button
        className="lm-bed kTrigger"
        title={t("Search everything") + " (Ctrl+K)"}
        aria-label={t("Search everything")}
        onClick={showPalette}
      >
        <IconSearch size={18} />
        <Kbd>Ctrl K</Kbd>
      </button>
      {detail && (
        <Button on={inspect} leading={<IconFileSliders />} onClick={() => setInspect(!inspect)}>
          {t("Inspector")}
        </Button>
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
