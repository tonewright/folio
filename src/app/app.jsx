// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef, useState } from "react";
import { Button } from "@lumen/core";
import { usePages } from "../backend/answer";
import { searchFiles } from "../backend/backend";
import { Browse } from "../browse/browse";
import { BrowseLoading } from "../browse/loading";
import { usePlace } from "../browse/place";
import { Recent } from "../browse/recent";
import { Ask } from "../extract/ask";
import { EntryMenu } from "../extract/entry-menu";
import { Note } from "../extract/note";
import { Queue } from "../extract/queue";
import { changeLanguage, locale, t } from "../i18n";
import { Palette } from "../palette/palette";
import { Failure, Mending } from "../parts/failure";
import { Notice } from "../parts/notice";
import { Offer } from "../plugins/offer";
import { PluginMenu } from "../plugins/plugin-menu";
import { usePlugins } from "../plugins/use-plugins";
import { Settings } from "../settings/settings";
import { isEditing, queryOf } from "../state/browser";
import { useBrowser } from "../state/browsing";
import { useExtraction } from "../state/extraction";
import { useSession } from "../state/session";
import { stored } from "../storage";
import { Frame } from "./frame";
import { useKeys } from "./keys";
import { Rail } from "./rail";
import { Start } from "./start";
import { TopBar } from "./topbar";

export function App() {
  const [language, setLanguage] = useState(locale);
  const [view, act] = useBrowser();
  const [palette, setPalette] = useState(false);
  // What was right-clicked, as `EntryMenu` has it, or null.
  const [clicked, setClicked] = useState(null);
  const extracted = useExtraction();
  const plugins = usePlugins();
  const extraction = {
    ...extracted,
    start(entries) {
      act.show("queue");
      extracted.start(entries);
    },
  };
  const field = useRef();
  const scroller = useRef();

  const session = useSession({
    onReset() {
      act.reset();
      setClicked(null);
      extracted.reset();
    },
    onOpen: (report) => act.start(report, { grid: stored("grid", true) }),
  });
  const { report, active, busy, finding, games, error } = session;
  const { place } = view;
  const browsing = view.screen === "browse";
  const plugin = plugins.running.find(({ id }) => id === view.plugin);
  const query = queryOf(place);
  const files = usePages(
    session.id,
    report && JSON.stringify(query),
    (offset, limit) => searchFiles(query, offset, limit),
    query.text !== "",
  );
  const at = usePlace(session.id, files, query, place.file);

  useKeys({
    view,
    act,
    files,
    at,
    field,
    scroller,
    opened: !!report,
    blocked: palette || plugins.offered || extraction.asked || busy,
    togglePalette: () => setPalette((shown) => !shown),
  });

  function menu(e, entries, after) {
    e.preventDefault();
    setClicked({ x: e.clientX, y: e.clientY, entries, after });
  }

  const again = (
    <>
      <Button onClick={() => act.showSettings()}>{t("Game settings")}</Button>
      <Button variant="accent" onClick={() => session.mount(active)}>
        {t("Open")}
      </Button>
    </>
  );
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
          toPlugins={view.screen === "plugins"}
          games={games}
          active={active}
          save={session.save}
          remove={(id) => {
            act.leaveSettings();
            session.remove(id);
          }}
          plugins={plugins}
          exit={act.leaveSettings}
        />
      );
    if (busy || (!active && !games.length && finding)) return <BrowseLoading />;
    if (!active) return <Start games={games} choose={session.mount} add={() => act.showSettings("new")} />;
    if (!report)
      return error ? (
        <Failure title={t("Could not open archives")} fault={error}>
          {again}
        </Failure>
      ) : (
        <Notice title={t("No game open")} hint={t("Choose a game to browse its files.")}>
          {again}
        </Notice>
      );
    if (view.screen === "queue") return <Queue session={session} extraction={extraction} act={act} />;
    const shown = { session, view, act, scroller, extraction, menu };
    return browsing ? <Browse {...shown} plugin={plugin} files={files} at={at} /> : <Recent {...shown} />;
  }

  return (
    <Frame>
      {palette && <Palette session={session} recents={view.recents} act={act} close={() => setPalette(false)} />}
      {plugins.offered && <Offer offered={plugins.offered} accept={plugins.accept} decline={plugins.decline} />}
      {report && extraction.asked && <Ask session={session} extraction={extraction} />}
      {report && clicked && (
        <EntryMenu
          key={clicked.x + " " + clicked.y + " " + clicked.entries[0].key}
          menu={clicked}
          session={session}
          extraction={extraction}
          close={() => setClicked((present) => (present === clicked ? null : present))}
        />
      )}
      {report && extraction.note && view.screen !== "queue" && (
        <Note
          session={session}
          added={extraction.note.added}
          show={() => {
            extraction.dismiss();
            act.show("queue");
          }}
        />
      )}
      <Rail screen={view.screen} session={session} extraction={extraction} act={act} />
      <div className="column">
        <TopBar view={view} act={act} session={session} field={field}>
          <PluginMenu
            running={plugins.running}
            open={browsing && plugin ? plugin.id : null}
            show={act.showPlugin}
            manage={() => act.showSettings("plugins")}
          />
        </TopBar>
        <Mending value={() => act.showSettings()}>{content()}</Mending>
      </div>
    </Frame>
  );
}
