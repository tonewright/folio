import { Palette, Picker, matches, typing } from "./search";
import { createRoot } from "react-dom/client";
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Button, BarButton, Capsule, glyph, Kbd } from "@lumen/core";
import {
  ArrowLeft,
  ArrowRight,
  File,
  Archive,
  Search,
  Settings,
  FileSliders,
  ChevronRight,
  ChevronLeft,
  Layers,
  X,
  Library,
  LayoutGrid,
  List,
  Box,
  Minus,
  Square,
  Plus,
  LockKeyhole,
  History,
} from "lucide-react";
import "@lumen/core/styles.css";
import "./ui.css";
import { Settings as Preferences } from "./settings";
import { View } from "./view";
const [
  Left,
  Right,
  Doc,
  Pak,
  Find,
  Gear,
  Details,
  Next,
  Prev,
  Stack,
  Close,
  Books,
  Grid,
  Rows,
  Cube,
  Min,
  Max,
  Add,
  Lock,
  Recent,
] = [
  ArrowLeft,
  ArrowRight,
  File,
  Archive,
  Search,
  Settings,
  FileSliders,
  ChevronRight,
  ChevronLeft,
  Layers,
  X,
  Library,
  LayoutGrid,
  List,

  Box,
  Minus,
  Square,
  Plus,
  LockKeyhole,
  History,
].map(glyph);
const types = [
  { id: "packages", label: "Packages" },
  { id: "all", label: "All files" },
];
const stored = (k, f) => {
  try {
    return JSON.parse(localStorage.getItem("folio." + k)) ?? f;
  } catch {
    return f;
  }
};
const store = (k, v) => localStorage.setItem("folio." + k, JSON.stringify(v));
const count = (n) => n.toLocaleString();
const win = getCurrentWindow();
function Frame({ children }) {
  return (
    <>
      <div className="strip" data-tauri-drag-region>
        <b>FOLIO</b>
        <button aria-label="Minimize" onClick={() => win.minimize()}>
          <Min size={14} />
        </button>
        <button aria-label="Maximize or restore" onClick={() => win.toggleMaximize()}>
          <Max size={12} />
        </button>
        <button aria-label="Close Folio" onClick={() => win.close()}>
          <Close size={15} />
        </button>
      </div>
      <div className="front">{children}</div>
    </>
  );
}
function packet(buf) {
  const n = new DataView(buf).getUint32(0, true);
  const item = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 4, n)));
  return { ...item, size: item.bytes, bytes: buf.slice(4 + n) };
}
function Thumb({ item }) {
  const ref = useRef();
  useEffect(() => {
    if (!ref.current || !item?.width) return;
    const pixels = new Uint8ClampedArray(item.bytes);
    for (let i = 3; i < pixels.length; i += 4) pixels[i] = 255;
    ref.current.getContext("2d").putImageData(new ImageData(pixels, item.width, item.height), 0, 0);
  }, [item]);
  const Icon = item?.kind?.includes("Mesh") ? Cube : item ? Stack : Doc;
  return (
    <div className="thumb">
      {item?.width ? <canvas ref={ref} width={item.width} height={item.height} /> : <Icon size={34} />}
    </div>
  );
}
function Gallery({ paths, go, grid }) {
  const [images, put] = useState({});
  useEffect(() => {
    let live = true;
    put({});
    const packages = paths.filter((s) => /\.(uasset|umap)$/i.test(s));
    async function load() {
      for (let i = 0; i < packages.length && live; i += 10) {
        const paths = packages.slice(i, i + 10);
        const buf = await invoke("thumbnails", { paths });
        if (!live) return;
        const view = new DataView(buf),
          next = {};
        let at = 0;
        for (const path of paths) {
          const len = view.getUint32(at, true);
          at += 4;
          if (len) next[path] = packet(buf.slice(at, at + len));
          at += len;
        }
        put((old) => ({ ...old, ...next }));
      }
    }
    if (grid) load().catch(() => {});
    return () => {
      live = false;
    };
  }, [paths, grid]);
  return (
    <div className={grid ? "gallery" : "listing"}>
      {paths.map((s) => {
        const split = s.lastIndexOf("/") + 1,
          name = s.slice(split),
          item = images[s];
        return (
          <button key={s} onClick={() => go(s)} className={grid ? "tile" : "asset lm-bed lm-bed--row"} title={s}>
            {grid ? <Thumb item={item} /> : <Doc />}
            <span>
              {grid ? name.replace(/\.uasset$/i, "") : name}
              <small>{grid ? item?.kind || name.split(".").pop() : s.slice(0, split)}</small>
            </span>
          </button>
        );
      })}
    </div>
  );
}
const empty = { paths: [], count: 0 };
function App() {
  const [list, update] = useState([]),
    [active, pick] = useState(null),
    [screen, route] = useState("library"),
    [prefs, defaults] = useState(stored("packages", true));
  const [report, set] = useState(null),
    [busy, wait] = useState(false),
    [error, fail] = useState("");
  const [packages, type] = useState(true),
    [grid, tiles] = useState(true),
    [page, show] = useState(empty);
  const [query, filter] = useState(""),
    [offset, skip] = useState(0),
    [searching, find] = useState(false);
  const [path, select] = useState(""),
    [data, read] = useState(null),
    [problem, why] = useState("");
  const [past, back] = useState([]),
    [future, forward] = useState([]),
    [history, record] = useState([]),
    [inspect, toggle] = useState(false);
  const [palette, prompt] = useState(false),
    [scope, narrow] = useState(""),
    [local, context] = useState({}),
    [end, returnTo] = useState("library");
  const viewQuery = screen === "library" ? query : local[screen] || "";
  const fullQuery = [scope, query].filter(Boolean).join(" ");
  const locked = useRef(false),
    search = useRef(),
    box = useRef(),
    previous = useRef("library");
  async function mount(p) {
    if (locked.current) return;
    locked.current = true;
    narrow("");
    context({});
    prompt(false);
    pick(p);
    route("library");
    wait(true);
    set(null);
    fail("");
    filter("");
    skip(0);
    find(false);
    select("");
    read(null);
    back([]);
    forward([]);
    record([]);
    show(empty);
    try {
      const report = await invoke("mount", { profile: p });
      type(stored("packages", true) && report.packages > 0);
      tiles(report.packages > 0 && stored("grid", true));
      set(report);
      if (!report.files) route("report");
    } catch (e) {
      fail(String(e));
    } finally {
      wait(false);
      locked.current = false;
    }
  }
  useEffect(() => {
    invoke("profiles")
      .then((detected) => {
        const saved = stored("games", null);
        const all = saved ? [detected[0], ...saved] : detected;
        update(all);
        mount(all[0]);
      })
      .catch((e) => fail(String(e)));
  }, []);
  function save(p) {
    const next = list.some((g) => g.id === p.id) ? list.map((g) => (g.id === p.id ? p : g)) : [...list, p];
    store("games", next.slice(1));
    store("packages", prefs);
    update(next);
    mount(p);
  }
  function remove(id) {
    const next = list.filter((g) => g.id !== id);
    store("games", next.slice(1));
    update(next);
    mount(next[0]);
  }
  async function close() {
    await invoke("close_game");
    set(null);
    read(null);
    select("");
    record([]);
    narrow("");
    context({});
    show(empty);
    route("library");
    fail("");
  }
  function settings(add = false) {
    defaults(stored("packages", true));
    if (!editing) previous.current = screen;
    route(add ? "new" : "settings");
  }
  useEffect(() => {
    if (!report) return;
    let live = true;
    const timer = setTimeout(
      () =>
        invoke("search", { query: fullQuery, packages, offset })
          .then((result) => {
            if (live) {
              show({ ...result, term: fullQuery });
              if (box.current) box.current.scrollTop = 0;
            }
          })
          .catch((e) => {
            if (live) fail(String(e));
          }),
      130,
    );
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [fullQuery, packages, offset, report]);
  useEffect(() => {
    if (!path) return;
    let live = true;
    why("");
    read(null);
    invoke("preview", { path })
      .then((buf) => {
        if (live) read(packet(buf));
      })
      .catch((e) => {
        if (live) why(String(e));
      });
    record((old) => [path, ...old.filter((s) => s !== path)].slice(0, 40));
    return () => {
      live = false;
    };
  }, [path]);
  const editing = screen === "settings" || screen === "new",
    library = screen === "library",
    recent = screen === "recent",
    detail = screen === "detail";
  function go(next) {
    toOpen.current = null;
    if (!detail) returnTo(recent ? "recent" : "library");
    if (detail && path !== next) back([...past, path]);
    else if (!detail) back([]);
    forward([]);
    select(next);
    route("detail");
  }
  function up() {
    if (!past.length) return route(end);
    forward([path, ...future]);
    back(past.slice(0, -1));
    select(past.at(-1));
  }
  const recentPaths = history.filter((s) => matches(s, local.recent || ""));
  const localView = library || recent || screen === "report";
  const toOpen = useRef(null);
  function setText(v) {
    toOpen.current = null;
    if (library) {
      skip(0);
      filter(v);
    } else context((old) => ({ ...old, [screen]: v }));
  }
  useEffect(() => {
    if (library && toOpen.current === page.term && page.term === fullQuery) {
      toOpen.current = null;
      if (page.paths[0]) go(page.paths[0]);
    }
  }, [page]);
  function focus(first = "") {
    if (!localView) return;
    if (first) setText(viewQuery + first);
    find(true);
    requestAnimationFrame(() => {
      const el = search.current;
      if (el) {
        el.focus();
        el.setSelectionRange(el.value.length, el.value.length);
      }
    });
  }
  function clear() {
    toOpen.current = null;
    if (viewQuery || searching) {
      setText("");
      find(false);
    } else if (library && scope) {
      narrow("");
      skip(0);
    } else if (!library) route(detail ? end : "library");
  }
  function results(q) {
    filter("");
    find(false);
    skip(0);
    type(false);
    narrow(q);
    route("library");
  }
  useEffect(() => {
    function press(e) {
      if (e.isComposing || e.defaultPrevented) return;
      const menu = document.querySelector(".pickMenu");
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        if (menu) document.querySelector('.lm-select[aria-expanded="true"]')?.click();
        prompt((p) => !p);
        return;
      }
      if (palette || menu || busy) return;
      const writing = e.target.matches?.("input,textarea,[contenteditable=true]");
      if (editing) {
        if (!writing && typing(e)) {
          const el = document.querySelector(".profiles input");
          if (el) {
            e.preventDefault();
            el.focus();
            document.execCommand("insertText", false, e.key);
          }
        }
        return;
      }
      if (!report) return;
      if (e.key === "Escape") {
        e.preventDefault();
        clear();
        return;
      }
      if (e.key === "Enter" && search.current && e.target === search.current) {
        const first = recent ? recentPaths[0] : library && page.term === fullQuery ? page.paths[0] : null;
        if (first) go(first);
        else if (library && page.term !== fullQuery) toOpen.current = fullQuery;
        return;
      }
      if (e.key === "ArrowDown" && e.target === search.current) {
        e.preventDefault();
        box.current?.querySelector("button")?.focus();
        return;
      }
      if (writing) return;
      if ((e.key === "/" || (e.ctrlKey && e.key === "f")) && localView) {
        e.preventDefault();
        focus();
        return;
      }
      if (localView && typing(e)) {
        e.preventDefault();
        focus(e.key);
      }
    }
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  });
  function rail(label, Icon, on, click, disabled = false) {
    return (
      <button
        className="lm-bed railbtn"
        title={label}
        aria-label={label}
        aria-pressed={on}
        disabled={disabled || busy}
        onClick={click}
      >
        <Icon size={19} />
      </button>
    );
  }
  const listView = library || recent;
  return (
    <Frame>
      {palette && (
        <Palette
          close={() => prompt(false)}
          go={go}
          report={report}
          active={active}
          list={list}
          history={history}
          route={route}
          mount={mount}
          settings={settings}
          results={results}
        />
      )}
      <nav className="rail">
        {rail("Library", Books, library || detail, () => route("library"))}
        {rail("Archives", Pak, screen === "report", () => route("report"), !report)}
        {rail("Recent assets", Recent, recent, () => route("recent"), !report)}
        <span className="space" />
        {rail("Add game", Add, screen === "new", () => settings(true), !active)}
        {rail("Settings", Gear, screen === "settings", () => settings(), !active)}
      </nav>
      <div className="column">
        <header className="top" data-tauri-drag-region>
          {detail ? (
            <>
              <BarButton label="Back" onClick={up}>
                <Left />
              </BarButton>
              <BarButton
                label="Forward"
                disabled={!future.length}
                onClick={() => {
                  back([...past, path]);
                  forward(future.slice(1));
                  select(future[0]);
                }}
              >
                <Right />
              </BarButton>
              <span className="crumb" title={path}>
                {path}
              </span>
            </>
          ) : (
            <h2>
              {editing ? "Settings" : recent ? "Recent assets" : library ? "Library" : "Archives"}{" "}
              {listView && report && <small>{count(recent ? recentPaths.length : page.count)}</small>}
            </h2>
          )}
          {library && report && (
            <Capsule
              items={types}
              active={packages ? "packages" : "all"}
              onSelect={(v) => {
                skip(0);
                type(v === "packages");
              }}
              ariaLabel="File types"
            />
          )}
          <span className="space" data-tauri-drag-region />
          {localView && report && (
            <>
              {searching || viewQuery ? (
                <div className="lm-field search">
                  <Find />
                  <input
                    aria-label="Filter results"
                    type="search"
                    ref={search}
                    value={viewQuery}
                    onChange={(e) => setText(e.target.value)}
                    placeholder={library && scope ? "Filter these matches" : "Filter results"}
                  />
                  <BarButton
                    label="Clear filter"
                    onClick={() => {
                      setText("");
                      find(false);
                    }}
                  >
                    <Close />
                  </BarButton>
                </div>
              ) : (
                library &&
                report.locked > 0 && (
                  <Button size="sm" leading={<Lock />} onClick={() => route("report")}>
                    {report.locked} locked
                  </Button>
                )
              )}
              {library && (
                <BarButton
                  label={grid ? "List view" : "Grid view"}
                  title={grid ? "List view" : "Grid view"}
                  onClick={() => {
                    tiles(!grid);
                    store("grid", !grid);
                  }}
                >
                  {grid ? <Rows /> : <Grid />}
                </BarButton>
              )}
            </>
          )}
          <button
            className="lm-bed kTrigger"
            title="Search everything (Ctrl+K)"
            aria-label="Search everything"
            onClick={() => prompt(true)}
          >
            <Find size={18} />
            <Kbd>Ctrl K</Kbd>
          </button>
          {detail && (
            <Button on={inspect} leading={<Details />} onClick={() => toggle(!inspect)}>
              Inspector
            </Button>
          )}
          {editing ? (
            <Button leading={<Left />} onClick={() => route(previous.current)}>
              Back
            </Button>
          ) : (
            active && (
              <Picker
                name="Game profile"
                game
                disabled={busy}
                options={list}
                value={active.id}
                onChange={(id) => mount(list.find((p) => p.id === id))}
              />
            )
          )}
        </header>
        {editing ? (
          <Preferences
            key={screen}
            adding={screen === "new"}
            list={list}
            active={active}
            save={save}
            remove={remove}
            exit={() => route(previous.current)}
            packages={prefs}
            setPackages={defaults}
          />
        ) : !report ? (
          <div className="notice">
            <h2>{busy ? "Opening " + active.name + "…" : error ? "Could not open archives" : "Game closed"}</h2>
            <p>{error || (!busy ? "Open a profile to browse its files." : "Reading archive indexes with Urtext.")}</p>
            {!busy && active && (
              <div>
                <Button variant="accent" onClick={() => mount(active)}>
                  Open {active.name}
                </Button>
                <Button onClick={() => settings()}>Game settings</Button>
              </div>
            )}
          </div>
        ) : listView ? (
          <>
            {library && scope && (
              <div className="scope">
                Search results for <span>{scope}</span>
                <BarButton
                  label="Clear result set"
                  onClick={() => {
                    narrow("");
                    skip(0);
                  }}
                >
                  <Close />
                </BarButton>
                Type to filter these matches
              </div>
            )}
            <div className="collection" ref={box}>
              {(recent ? recentPaths : page.paths).length ? (
                <Gallery paths={recent ? recentPaths : page.paths} grid={library && grid} go={go} />
              ) : (
                <div className="notice">
                  <h2>
                    {viewQuery
                      ? "No matching paths"
                      : recent
                        ? "No recent assets"
                        : !report.files
                          ? "No accessible files"
                          : "No matching paths"}
                  </h2>
                  <p>
                    {recent
                      ? "Open a file in the library."
                      : error ||
                        (!report.files
                          ? "Review the archive report for this profile."
                          : "Try another search or switch file types.")}
                  </p>
                  <Button onClick={() => route(recent ? "library" : "report")}>
                    {recent ? "Library" : "Archive report"}
                  </Button>
                </div>
              )}
            </div>
            {library && page.count > 80 && (
              <div className="pager">
                <BarButton label="Previous page" disabled={!offset} onClick={() => skip(offset - 80)}>
                  <Prev />
                </BarButton>
                {count(offset + 1)} – {count(offset + page.paths.length)} of {count(page.count)}
                <BarButton label="Next page" disabled={offset + 80 >= page.count} onClick={() => skip(offset + 80)}>
                  <Next />
                </BarButton>
              </div>
            )}
          </>
        ) : detail ? (
          problem ? (
            <div className="notice">
              <h2>Preview unavailable</h2>
              <p>{problem}</p>
              <Button onClick={() => settings()}>Game settings</Button>
            </div>
          ) : data ? (
            <View key={path} path={path} data={data} go={go} inspect={inspect} />
          ) : (
            <div className="notice">Reading…</div>
          )
        ) : (
          <div className="report">
            <h1>{active.name}</h1>
            <p>
              {report.mounted} mounted · {report.locked} locked · {count(report.files)} files · {count(report.packages)}{" "}
              packages
            </p>
            {report.locked > 0 && <p>Choose an authorized local key file in settings to read encrypted archives.</p>}
            <Button variant="accent" onClick={() => settings()}>
              Game settings
            </Button>{" "}
            {report.files > 0 && <Button onClick={() => route("library")}>Open library</Button>}{" "}
            <Button onClick={close}>Close game</Button>
            <div className="problems">
              {viewQuery && !report.messages.some((m) => matches(m, viewQuery)) && <p>No matching archives</p>}
              {report.messages
                .filter((m) => matches(m, viewQuery))
                .map((msg, i) => (
                  <div key={i}>{msg}</div>
                ))}
            </div>
          </div>
        )}
      </div>
    </Frame>
  );
}
createRoot(document.getElementById("root")).render(<App />);
