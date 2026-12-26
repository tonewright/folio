// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useMemo, useRef, useState } from "react";
import { Button } from "@lumen/core";
import { usePages } from "../backend/answer";
import { searchFiles } from "../backend/backend";
import { Browse } from "../browse/browse";
import { BrowseLoading } from "../browse/loading";
import { usePlace } from "../browse/place";
import { Recent } from "../browse/recent";
import { changeLanguage, diagnostic, locale, t } from "../i18n";
import { Palette } from "../palette/palette";
import { Notice } from "../parts/notice";
import { Settings } from "../settings/settings";
import { isEditing, queryOf, START, steps } from "../state/browser";
import { useSession } from "../state/session";
import { stored } from "../storage";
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
  const field = useRef();
  const scroller = useRef();

  const session = useSession({
    onReset: act.reset,
    onOpen: (report) => act.start(report, { grid: stored("grid", true) }),
  });
  const { report, active, busy, error } = session;
  const { place } = view;
  const browsing = view.screen === "browse";
  const query = queryOf(place);
  const files = usePages(
    session.id,
    report && JSON.stringify(query),
    (offset, limit) => searchFiles(query, offset, limit),
    query.text ? TYPING_DELAY : 0,
  );

  const at = usePlace(session.id, files, query, place.file);

  function focusFind(typed) {
    if (typed) act.find(place.text + typed);
    requestAnimationFrame(() => {
      const input = field.current;
      input?.focus();
      input?.setSelectionRange(input.value.length, input.value.length);
    });
  }
  /** Opens the file `by` places after the open one. */
  function step(by) {
    const path = at < 0 ? undefined : files.item(at + by);
    if (path) act.step({ path, archive: query.archive });
  }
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
    back: act.back,
    forward: act.forward,
    next: () => step(1),
    previous: () => step(-1),
    openFirst() {
      files.whenReady((list) => {
        const path = list?.items[0];
        if (path) act.pickFrom(place, { path, archive: query.archive });
      });
    },
    enterList: () => scroller.current?.querySelector("button")?.focus(),
    find: () => focusFind(),
    findInFile() {
      const input = document.querySelector(".viewBar input") ?? field.current;
      input?.focus();
      input?.select();
    },
    type: focusFind,
  };
  useEffect(() => {
    function press(e) {
      const inPicker = e.target.closest?.(".lm-picker") && !e.ctrlKey && e.key !== "Escape";
      const command = shortcut(e, {
        blocked: palette || busy || inPicker || !!document.querySelector(".lm-picker__menu"),
        editing: isEditing(view),
        opened: !!report,
        viewing: browsing && !!place.file,
        writing: !!e.target.matches?.("input,textarea,[contenteditable=true]"),
        inFind: !!field.current && e.target === field.current,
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
          save={session.save}
          remove={(id) => {
            act.leaveSettings();
            session.remove(id);
          }}
          exit={act.leaveSettings}
        />
      );
    if (busy || (!active && !error)) return <BrowseLoading />;
    if (!report)
      return (
        <Notice
          title={error ? t("Could not open archives") : t("No game open")}
          hint={diagnostic(error) || t("Choose a game to browse its files.")}
        >
          {active && (
            <>
              <Button onClick={() => act.showSettings()}>{t("Game settings")}</Button>
              <Button variant="accent" onClick={() => session.mount(active)}>
                {t("Open")}
              </Button>
            </>
          )}
        </Notice>
      );
    const shown = { session, view, act, scroller };
    return browsing ? <Browse {...shown} files={files} at={at} /> : <Recent {...shown} />;
  }

  return (
    <Frame>
      {palette && <Palette session={session} recents={view.recents} act={act} close={() => setPalette(false)} />}
      <Rail screen={view.screen} session={session} act={act} />
      <div className="column">
        <TopBar view={view} act={act} session={session} field={field} />
        {content()}
      </div>
    </Frame>
  );
}
