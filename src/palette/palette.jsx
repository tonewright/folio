// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect, useRef, useState } from "react";
import { Kbd, Skeleton } from "@lumen/core";
import { useSearch } from "../backend/answer";
import { count, diagnostic, gameName, t } from "../i18n";
import {
  IconArchive,
  IconCheck,
  IconFile,
  IconGamepad,
  IconHistory,
  IconLayers,
  IconLibrary,
  IconListFilter,
  IconPlus,
  IconSearch,
  IconSettings,
} from "../icons";
import { fileName, folderName, isPackage, matches } from "../paths";
import "./palette.css";

// Files listed before "Show all".
const SHOWN = 12;
const RECENT = 4;
const TYPING_DELAY = 75;

/** The Ctrl+K search over every file, the games and the screens. */
export function Palette({ session, recents, act, close }) {
  const { report, active, games } = session;
  const dialog = useRef();
  const field = useRef();
  const rows = useRef();
  const [query, setQuery] = useState("");
  const [cursor, setCursor] = useState(0);
  const q = query.trim();
  const found = useSearch(
    session.id,
    q && report ? { query: q, packages: false, offset: 0, limit: SHOWN } : null,
    TYPING_DELAY,
  );
  useLayoutEffect(() => {
    const element = dialog.current;
    element.showModal();
    field.current.focus();
    return () => element.close();
  }, []);

  const fileOption = (group) => (path) => ({
    group,
    Icon: isPackage(path) ? IconLayers : IconFile,
    label: fileName(path),
    hint: folderName(path),
    run: () => act.open(path),
  });
  function commandOptions() {
    const group = t("Navigate");
    const screens = report
      ? [
          { group, Icon: IconLibrary, label: t("Library"), run: () => act.show("library") },
          { group, Icon: IconArchive, label: t("Archives"), run: () => act.show("report") },
          { group, Icon: IconHistory, label: t("Recent assets"), run: () => act.show("recent") },
        ]
      : [];
    const settings = [
      { group, Icon: IconSettings, label: t("Settings"), run: () => act.showSettings() },
      { group, Icon: IconPlus, label: t("Add game"), run: () => act.showSettings("new") },
    ];
    const profiles = games.map((game) => {
      const current = !!report && game.id === active?.id;
      const run = () => (current ? act.show("library") : session.mount(game));
      return { group: t("Games"), Icon: IconGamepad, label: gameName(game), current, run };
    });
    return [...screens, ...settings, ...profiles].filter((option) => matches(option.label, q));
  }
  function listOptions({ paths, count: total } = { paths: [], count: 0 }) {
    const all = {
      group: t("Results"),
      Icon: IconListFilter,
      label: t("Show all") + " · " + count(total),
      run: () => act.narrow(q),
    };
    const files = q
      ? [...paths.map(fileOption(t("Packages and files"))), ...(total ? [all] : [])]
      : recents.slice(0, RECENT).map(fileOption(t("Recent assets")));
    return [...files, ...commandOptions()];
  }

  const options = listOptions(found.ready ? found.value : undefined);
  const total = (found.ready && found.value?.count) || 0;
  const index = Math.min(cursor, options.length - 1);
  function run(option) {
    if (!option) return;
    close();
    option.run();
  }
  function press(e) {
    if (e.nativeEvent.isComposing) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      setCursor(Math.max(0, Math.min(options.length - 1, index + (e.key === "ArrowDown" ? 1 : -1))));
    } else if (e.key === "Enter") {
      const showAll = e.ctrlKey;
      // Before the results are in, the first of them is meant, whatever row was marked without them.
      const row = found.pending ? 0 : index;
      const choose = (value) => run(showAll && value?.count ? { run: () => act.narrow(q) } : listOptions(value)[row]);
      if (q && report) found.whenReady(choose);
      else choose();
    } else if (e.key === "Escape") {
      close();
    } else return;
    e.preventDefault();
  }
  useLayoutEffect(() => {
    rows.current?.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [index, q, found.ready]);

  return (
    <dialog
      ref={dialog}
      aria-label={t("Search everything")}
      className="palette"
      onCancel={close}
      onClick={(e) => {
        if (e.target === dialog.current) close();
      }}
    >
      <section>
        <div className="prompt">
          <IconSearch size={20} />
          <input
            ref={field}
            role="combobox"
            aria-controls="choices"
            aria-expanded="true"
            aria-activedescendant={index >= 0 ? "row" + index : undefined}
            aria-label={t("Search files, games and commands")}
            placeholder={t("Search files, games and commands")}
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setCursor(0);
            }}
            onKeyDown={press}
          />
          <Kbd>Esc</Kbd>
        </div>
        <div className="commands" ref={rows} role="listbox" id="choices" aria-label={t("Results")}>
          {found.pending && (
            <div className="entry" role="status" aria-label={t("Searching")}>
              <Skeleton width="58%" />
            </div>
          )}
          {found.ready && found.error && <p>{diagnostic(found.error)}</p>}
          {options.map(({ Icon, label, group, hint, current }, i) => (
            <div key={i}>
              {group !== options[i - 1]?.group && <h4>{group}</h4>}
              <div
                role="option"
                aria-selected={i === index}
                aria-current={current || undefined}
                id={"row" + i}
                className="entry lm-bed lm-bed--row"
                data-lit={i === index ? "" : undefined}
                onMouseMove={() => setCursor(i)}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => run(options[i])}
              >
                <Icon size={17} />
                <div className="entryText">
                  <div className="entryLabel">
                    <span>{label}</span>
                    {current && <IconCheck size={15} />}
                  </div>
                  {hint && <small>{hint}</small>}
                </div>
                {i === index && <Kbd>Enter</Kbd>}
              </div>
            </div>
          ))}
          {!found.pending && !options.length && <p>{t("No matches")}</p>}
        </div>
        <footer>
          <span>{report && active ? gameName(active) : "Folio"}</span>
          {total > 0 ? (
            <span>
              <Kbd>Ctrl</Kbd> + <Kbd>Enter</Kbd> {t("Show all")} · {count(total)}
            </span>
          ) : (
            <span>↑ ↓ {t("Navigate")}</span>
          )}
        </footer>
      </section>
    </dialog>
  );
}
