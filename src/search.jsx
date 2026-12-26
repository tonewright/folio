import { useEffect, useRef, useState, useLayoutEffect } from "react";
import { t, count, gameName, diagnostic } from "./i18n";
import { Kbd, glyph, Skeleton } from "@lumen/core";
import { Search, File, Archive, History, Gamepad2, Settings, Library, ListFilter, Plus, Layers, Check } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import "./search.css";

const [Find, Doc, Pak, Recent, Pad, Gear, Books, Filter, Add, Stack, Tick] = [
  Search,
  File,
  Archive,
  History,
  Gamepad2,
  Settings,
  Library,
  ListFilter,
  Plus,
  Layers,
  Check,
].map(glyph);

export const matches = (s, q) =>
  q
    .toLowerCase()
    .trim()
    .split(/\s+/)
    .every((t) => s.toLowerCase().includes(t));
export const typing = (e) =>
  !e.ctrlKey && !e.metaKey && !e.altKey && !e.isComposing && e.key.length === 1 && e.key !== " " && !e.defaultPrevented;

export function Palette({ close, go, report, active, list, history, route, mount, settings, results }) {
  const dialog = useRef(),
    field = useRef(),
    rows = useRef();
  const [query, change] = useState(""),
    [cursor, move] = useState(0),
    [found, show] = useState(null);
  const q = query.trim();
  const ready = found?.q === q;
  useLayoutEffect(() => {
    const el = dialog.current;
    el.showModal();
    field.current.focus();
    return () => el.close();
  }, []);
  useEffect(() => {
    if (!q || !report) return;
    let live = true;
    const timer = setTimeout(
      () =>
        invoke("search", { query: q, packages: false, offset: 0 })
          .then((page) => {
            if (live) show({ ...page, q });
          })
          .catch((e) => {
            if (live) show({ q, error: String(e), paths: [], count: 0 });
          }),
      75,
    );
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [q, report]);
  const options = [];
  const push = (group, Icon, label, hint, run) => options.push({ group, Icon, label, hint, run });
  const file = (path, group) =>
    push(
      group,
      /\.(uasset|umap)$/i.test(path) ? Stack : Doc,
      path.split("/").pop(),
      path.slice(0, path.lastIndexOf("/") + 1),
      () => go(path),
    );
  if (!q) history.slice(0, 4).forEach((path) => file(path, t("Recent assets")));
  if (q && ready && report) {
    found.paths.slice(0, 12).forEach((path) => file(path, t("Packages and files")));
    if (found.count) push(t("Results"), Filter, t("Show all") + " · " + count(found.count), "", () => results(q));
  }
  for (const [Icon, label, action] of [
    [Books, t("Library"), () => route("library")],
    [Pak, t("Archives"), () => route("report")],
    [Recent, t("Recent assets"), () => route("recent")],
    [Gear, t("Settings"), () => settings()],
    [Add, t("Add game"), () => settings(true)],
  ]) {
    if (matches(label, q) && (report || Icon === Gear || Icon === Add)) push(t("Navigate"), Icon, label, "", action);
  }
  for (const g of list) {
    const label = gameName(g);
    if (!matches(label, q)) continue;
    const current = !!report && g.id === active?.id;
    options.push({
      group: t("Games"),
      Icon: Pad,
      label,
      current,
      run: () => (current ? route("library") : mount(g)),
    });
  }
  const index = Math.min(cursor, options.length - 1);
  const run = (item) => {
    if (item) {
      close();
      item.run();
    }
  };
  useLayoutEffect(() => {
    rows.current?.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [index, q, ready]);
  const pending = q && report && !ready;
  const queued = useRef(null);
  useEffect(() => {
    if (ready && q && queued.current?.q === q) {
      const all = queued.current.all;
      queued.current = null;
      if (all && found.count) {
        close();
        results(q);
      } else run(options[0]);
    }
  }, [q, ready]);
  function key(e) {
    if (e.isComposing) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      move(Math.max(0, Math.min(options.length - 1, index + (e.key === "ArrowDown" ? 1 : -1))));
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (pending) {
        queued.current = { q, all: e.ctrlKey };
        return;
      }
      if (e.ctrlKey && q && found?.count && report) {
        close();
        results(q);
      } else run(options[index]);
    } else if (e.key === "Escape") {
      e.preventDefault();
      close();
    }
  }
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
          <Find size={20} />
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
              queued.current = null;
              change(e.target.value);
              move(0);
            }}
            onKeyDown={key}
          />
          <Kbd>Esc</Kbd>
        </div>
        <div className="commands" ref={rows} role="listbox" id="choices" aria-label={t("Results")}>
          {pending && (
            <div className="entry" role="status" aria-label={t("Searching")}>
              <Skeleton width="58%" />
            </div>
          )}
          {ready && found?.error && <p>{diagnostic(found.error)}</p>}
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
                onMouseMove={() => move(i)}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => run(options[i])}
              >
                <Icon size={17} />
                <div className="entryText">
                  <div className="entryLabel">
                    <span>{label}</span>
                    {current && <Tick size={15} />}
                  </div>
                  {hint && <small>{hint}</small>}
                </div>
                {i === index && <Kbd>Enter</Kbd>}
              </div>
            </div>
          ))}
          {!pending && !options.length && <p>{t("No matches")}</p>}
        </div>
        <footer>
          <span>{report && active ? gameName(active) : "Folio"}</span>
          {q && ready && found.count > 0 && report ? (
            <span>
              <Kbd>Ctrl</Kbd> + <Kbd>Enter</Kbd> {t("Show all")} · {count(found.count)}
            </span>
          ) : (
            <span>↑ ↓ {t("Navigate")}</span>
          )}
        </footer>
      </section>
    </dialog>
  );
}
