// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Where the person is in the open game. Every function takes the present state and returns the next, and keeps no other.

/** How many paths a page of the library holds. */
export const PAGE = 80;
/** How many opened files are remembered. */
const RECENT = 40;

export const START = {
  /** "library", "recent", "report" (the archives), "detail" (one file), "settings" or "new" (settings of a new game). */
  screen: "library",
  /** The screen that settings return to. */
  beforeSettings: "library",
  /** The list that the open file came from. */
  origin: "library",

  /** The open file, and the files before and after it in the way it was reached. */
  path: "",
  past: [],
  future: [],
  /** The files opened, latest first. */
  recents: [],

  /** A search from the palette, which the library's filter narrows further. */
  scope: "",
  /** What is typed to filter each screen, by screen. */
  filters: {},
  /** Whether the filter field shows while it is empty. It then belongs to the present screen. */
  filtering: false,
  /** Whether the library leaves out files that are not packages. */
  packages: true,
  page: 0,
  /** Whether the library shows thumbnails. */
  grid: true,
};

export const isEditing = ({ screen }) => screen === "settings" || screen === "new";
export const isFilterable = ({ screen }) => screen === "library" || screen === "recent" || screen === "report";

/** What is typed to filter the present screen. */
export const filterOf = ({ screen, filters }) => filters[screen] ?? "";

/** What the library searches for. */
export const libraryQuery = ({ scope, filters }) => [scope, filters.library].filter(Boolean).join(" ");

const visit = (state, path) => ({
  ...state,
  path,
  recents: [path, ...state.recents.filter((other) => other !== path)].slice(0, RECENT),
});

export const steps = {
  /** Forgets the last game. */
  reset: ({ grid }) => ({ ...START, grid }),

  /** Shows a game that has opened: its library, or its archives if they hold no files. Settings stay in front. */
  start: (state, report, preferred) => ({
    ...state,
    [isEditing(state) ? "beforeSettings" : "screen"]: report.files ? "library" : "report",
    packages: preferred.packages && report.packages > 0,
    grid: preferred.grid && report.packages > 0,
  }),

  show: (state, screen) => ({ ...state, screen, filtering: false }),
  showSettings: (state, screen = "settings") => ({
    ...state,
    screen,
    beforeSettings: isEditing(state) ? state.beforeSettings : state.screen,
  }),
  leaveSettings: (state) => ({ ...state, screen: state.beforeSettings }),

  /** Opens a file. From another file it is one step further, and from a list a new start. */
  open(state, path) {
    if (state.screen !== "detail")
      return visit(
        {
          ...state,
          screen: "detail",
          origin: state.screen === "recent" ? "recent" : "library",
          past: [],
          future: [],
          filtering: false,
        },
        path,
      );
    if (path === state.path) return state;
    return visit({ ...state, past: [...state.past, state.path], future: [] }, path);
  },
  /** Opens a file that was asked for on `screen`, unless the person has left it since. */
  openFrom: (state, screen, path) => (state.screen === screen ? steps.open(state, path) : state),
  back(state) {
    if (!state.past.length) return { ...state, screen: state.origin };
    const past = state.past.slice(0, -1);
    return visit({ ...state, past, future: [state.path, ...state.future] }, state.past.at(-1));
  },
  forward(state) {
    if (!state.future.length) return state;
    const [next, ...future] = state.future;
    return visit({ ...state, past: [...state.past, state.path], future }, next);
  },

  filter: (state, text) => ({
    ...state,
    filters: { ...state.filters, [state.screen]: text },
    page: state.screen === "library" ? 0 : state.page,
  }),
  /** Shows the filter field, with `typed` added to it. */
  startFilter: (state, typed = "") => ({ ...steps.filter(state, filterOf(state) + typed), filtering: true }),
  clearFilter: (state) => ({ ...steps.filter(state, ""), filtering: false }),
  clearScope: (state) => ({ ...state, scope: "", page: 0 }),

  /** Narrows the library to a search over every file. */
  narrow: (state, scope) => ({
    ...state,
    screen: "library",
    scope,
    filters: { ...state.filters, library: "" },
    filtering: false,
    packages: false,
    page: 0,
  }),
  showPackages: (state, packages) => ({ ...state, packages, page: 0 }),
  turn: (state, pages) => ({ ...state, page: Math.max(0, state.page + pages) }),
  setGrid: (state, grid) => ({ ...state, grid }),

  /** Goes back by one: from the filter, then the scope, then the screen. */
  escape(state) {
    if (filterOf(state) || state.filtering) return steps.clearFilter(state);
    if (state.screen === "detail") return { ...state, screen: state.origin };
    if (state.screen !== "library") return { ...state, screen: "library" };
    return state.scope ? steps.clearScope(state) : state;
  },
};
