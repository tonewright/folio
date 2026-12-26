// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useMemo, useRef, useState } from "react";
import { Button } from "@lumen/core";
import { Archives } from "../archives/archives";
import { usePreview, useSearch } from "../backend/answer";
import { changeLanguage, diagnostic, locale, t } from "../i18n";
import { Files } from "../library/files";
import { GalleryLoading } from "../library/gallery";
import { Palette } from "../palette/palette";
import { Notice } from "../parts/notice";
import { matches } from "../paths";
import { Settings } from "../settings/settings";
import { filterOf, isEditing, isFilterable, libraryQuery, PAGE, START, steps } from "../state/browser";
import { useSession } from "../state/session";
import { store, stored } from "../storage";
import { Viewer, ViewerLoading } from "../viewer/viewer";
import { Frame } from "./frame";
import { Rail } from "./rail";
import { shortcut } from "./shortcuts";
import { TopBar } from "./topbar";

const TYPING_DELAY = 85;

/** Returns the state of `browser.js`, and each of its steps as a function that takes it. */
function useBrowser() {
  const [state, setState] = useState(START);
  const act = useMemo(() => {
    const bind = ([name, step]) => [name, (...args) => setState((state) => step(state, ...args))];
    return Object.fromEntries(Object.entries(steps).map(bind));
  }, []);
  return [state, act];
}

export function App() {
  const [language, setLanguage] = useState(locale);
  const [view, act] = useBrowser();
  const [palette, setPalette] = useState(false);
  const [inspect, setInspect] = useState(false);
  const field = useRef();
  const scroller = useRef();

  const session = useSession({
    onReset: act.reset,
    onOpen: (report) => act.start(report, { packages: stored("packages", true), grid: stored("grid", true) }),
  });
  const { report, active, busy, error } = session;
  const found = useSearch(
    session.id,
    report && { query: libraryQuery(view), packages: view.packages, offset: view.page * PAGE, limit: PAGE },
    TYPING_DELAY,
  );
  const file = usePreview(session.id, report && view.screen === "detail" ? view.path : null);
  const recents = useMemo(
    () => view.recents.filter((path) => matches(path, view.filters.recent ?? "")),
    [view.recents, view.filters.recent],
  );
  const recent = view.screen === "recent";

  function focusFilter(typed) {
    act.startFilter(typed);
    requestAnimationFrame(() => {
      const input = field.current;
      input?.focus();
      input?.setSelectionRange(input.value.length, input.value.length);
    });
  }
  const openFirst = (paths = []) => paths[0] && act.openFrom(view.screen, paths[0]);
  const commands = {
    palette() {
      document.querySelector('.lm-select[aria-expanded="true"]')?.click();
      setPalette((shown) => !shown);
    },
    findGame(key) {
      document.querySelector(".profiles input")?.focus();
      // Unlike setting the value, this sends the input event that React listens for.
      document.execCommand("insertText", false, key);
    },
    escape: act.escape,
    openFirst() {
      if (recent) openFirst(recents);
      else if (view.screen === "library") found.whenReady((page) => openFirst(page?.paths));
    },
    enterList: () => scroller.current?.querySelector("button")?.focus(),
    filter: () => focusFilter(),
    type: focusFilter,
  };
  useEffect(() => {
    function press(e) {
      const inPicker = e.target.closest?.(".lm-picker") && !e.ctrlKey && e.key !== "Escape";
      const command = shortcut(e, {
        blocked: palette || busy || inPicker || !!document.querySelector(".lm-picker__menu"),
        editing: isEditing(view),
        opened: !!report,
        filterable: isFilterable(view),
        writing: !!e.target.matches?.("input,textarea,[contenteditable=true]"),
        inFilter: !!field.current && e.target === field.current,
      });
      if (!command) return;
      e.preventDefault();
      if (command === "type" || command === "findGame") commands[command](e.key);
      else commands[command]();
    }
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  });

  function content() {
    if (isEditing(view))
      return (
        <Settings
          key={view.screen}
          language={language}
          onLanguage={(id) => {
            changeLanguage(id);
            setLanguage(id);
          }}
          adding={view.screen === "new"}
          games={session.games}
          active={active}
          save={(game, packagesFirst) => {
            store("packages", packagesFirst);
            session.save(game);
          }}
          remove={(id) => {
            act.leaveSettings();
            session.remove(id);
          }}
          exit={act.leaveSettings}
        />
      );
    if (busy || (!active && !error))
      return (
        <div className="collection">
          <GalleryLoading grid={view.grid} />
        </div>
      );
    if (!report)
      return (
        <Notice
          title={error ? t("Could not open archives") : t("No game open")}
          hint={diagnostic(error) || t("Choose a game to browse its files.")}
        >
          {active && (
            <>
              <Button variant="accent" onClick={() => session.mount(active)}>
                {t("Open")}
              </Button>
              <Button onClick={() => act.showSettings()}>{t("Game settings")}</Button>
            </>
          )}
        </Notice>
      );
    if (view.screen === "report")
      return (
        <Archives
          report={report}
          query={filterOf(view)}
          showSettings={() => act.showSettings()}
          showLibrary={() => act.show("library")}
          close={session.close}
        />
      );
    if (view.screen !== "detail")
      return <Files view={view} act={act} report={report} found={found} recents={recents} scroller={scroller} />;
    if (!file.ready) return <ViewerLoading />;
    if (file.error)
      return (
        <Notice title={t("Preview unavailable")} hint={diagnostic(file.error)}>
          <Button onClick={() => act.showSettings()}>{t("Game settings")}</Button>
        </Notice>
      );
    return <Viewer key={view.path} path={view.path} item={file.value} open={act.open} inspect={inspect} />;
  }

  return (
    <Frame>
      {palette && (
        <Palette session={session} recents={view.recents} act={act} close={() => setPalette(false)} />
      )}
      <Rail screen={view.screen} session={session} act={act} />
      <div className="column">
        <TopBar
          view={view}
          act={act}
          session={session}
          total={recent ? recents.length : found.ready ? found.value?.count : undefined}
          field={field}
          showPalette={() => setPalette(true)}
          inspect={inspect}
          setInspect={setInspect}
        />
        {content()}
      </div>
    </Frame>
  );
}
