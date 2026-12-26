import { useEffect, useRef, useState, useLayoutEffect } from "react";
import { Button, Select, SelectValue, Popover, ListBox, ListBoxItem } from "react-aria-components";
import { Kbd, glyph } from "@lumen/core";
import {
  Check,
  ChevronDown,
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
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import "./search.css";

const [Tick, Down, Find, Doc, Pak, Recent, Pad, Gear, Books, Filter, Add, Stack] = [
  Check,
  ChevronDown,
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
].map(glyph);

export function Picker({ name, options, value, onChange, disabled = false, game = false }) {
  return (
    <Select
      aria-label={name}
      className={game ? "profilePicker" : "enginePicker"}
      isDisabled={disabled}
      selectedKey={value}
      onSelectionChange={(key) => {
        if (key != null && key !== value) onChange(key);
      }}
    >
      <Button className={"lm-select" + (game ? " game" : "")}>
        <SelectValue className="choice">{() => options.find((item) => item.id === value)?.name || name}</SelectValue>
        <Down size={15} />
      </Button>
      <Popover className="pickMenu lm-glass" placement={game ? "bottom end" : "bottom start"} offset={6}>
        <ListBox className="pickList" items={options}>
          {(item) => (
            <ListBoxItem className="pickItem lm-bed lm-bed--row" id={item.id} textValue={item.name}>
              {({ isSelected }) => (
                <>
                  {game && <Pad />}
                  <span>{item.name}</span>
                  {isSelected && <Tick />}
                </>
              )}
            </ListBoxItem>
          )}
        </ListBox>
      </Popover>
    </Select>
  );
}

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
  if (!q) history.slice(0, 4).forEach((path) => file(path, "Recent assets"));
  if (q && ready && report) {
    found.paths.slice(0, 12).forEach((path) => file(path, "Packages and files"));
    if (found.count)
      push("Results", Filter, "Show all " + found.count.toLocaleString() + " matches", "Filter within these results", () =>
        results(q),
      );
  }
  for (const [Icon, label, action] of [
    [Books, "Library", () => route("library")],
    [Pak, "Archives", () => route("report")],
    [Recent, "Recent assets", () => route("recent")],
    [Gear, "Settings", () => settings()],
    [Add, "Add game", () => settings(true)],
  ]) {
    if (matches(label, q) && (report || Icon === Gear || Icon === Add)) push("Navigate", Icon, label, "", action);
  }
  for (const g of list)
    if (matches(g.name, q))
      push("Games", Pad, g.name, g.id === active?.id && report ? "Open" : "Open profile", () =>
        g.id === active?.id && report ? route("library") : mount(g),
      );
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
      aria-label="Quick search"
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
            aria-label="Search packages, files, games and commands"
            placeholder="Search packages, files, games and commands"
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
        <div className="commands" ref={rows} role="listbox" id="choices" aria-label="Results">
          {pending && <p>Searching…</p>}
          {ready && found?.error && <p>{found.error}</p>}
          {options.map(({ Icon, label, group, hint }, i) => (
            <div key={i}>
              {group !== options[i - 1]?.group && <h4>{group}</h4>}
              <div
                role="option"
                aria-selected={i === index}
                id={"row" + i}
                className="entry lm-bed lm-bed--row"
                data-lit={i === index ? "" : undefined}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => run(options[i])}
              >
                <Icon size={17} />
                <div>
                  {label}
                  {hint && <small>{hint}</small>}
                </div>
                {i === index && <Kbd>Enter</Kbd>}
              </div>
            </div>
          ))}
          {!pending && !options.length && <p>No matches</p>}
        </div>
        <footer>
          <span>{active?.name || "Folio"}</span>
          {q && ready && found.count > 0 && report ? (
            <span>
              <Kbd>Ctrl</Kbd> + <Kbd>Enter</Kbd> All {found.count.toLocaleString()} matches
            </span>
          ) : (
            <span>↑ ↓ Navigate</span>
          )}
        </footer>
      </section>
    </dialog>
  );
}
