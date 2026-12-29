// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Where the person is in the open game. Every function takes the present state and returns the next, and keeps no other.
//
// A place is a list of files and the one of them that is open. Going back restores all of it.

import { folderName } from "../paths.js";
import { allMarked, NO_MARKS, withMarked, withToggled } from "./marks.js";

/** How many opened files are remembered. */
const RECENT = 40;
/** How many places can be gone back to. */
const PAST = 200;

const HOME = {
  /** The number of the archive that is looked through, or null for the game as it sees its files. */
  archive: null,
  /** Empty, or a path that ends in a slash. The list holds every file below it. */
  folder: "",
  /** What is typed to find files. While it is not empty, every folder is searched. */
  text: "",
  /** The kind that the list is narrowed to, or null. */
  kind: null,
  /** The open file as src/backend/backend.js has it, or null. */
  file: null,
};

export const START = {
  /** "browse", "recent", "queue", or the settings: "settings", "new" with a new game, or "plugins" at those. */
  screen: "browse",
  /** The screen that settings return to. */
  beforeSettings: "browse",

  place: HOME,
  past: [],
  future: [],
  /** The files of the list that are marked, as src/state/marks.js has them. Another list or file starts with none. */
  marks: NO_MARKS,
  /** The files opened, latest first. */
  recents: [],

  /** The view last chosen, which the next file shows too if it can. */
  view: null,
  /** Whether the tree shows the archives, each with its own folders. */
  archives: false,
  /** The branches of the tree that are open, by `branchKey`. */
  open: new Set(),
  /** The id of the plugin whose panel is open beside the file, or null. There is one panel, so another plugin takes its place. */
  plugin: null,
  /** Whether a folder shows thumbnails. */
  grid: true,
};

const SETTINGS = ["settings", "new", "plugins"];
export const isEditing = ({ screen }) => SETTINGS.includes(screen);

/** The key of a folder in the tree. */
export const branchKey = (archive, folder) => (archive ?? "") + ":" + folder;

/** Returns the `{ archive, folder }` of a folder's key. */
export function branchOf(key) {
  const at = key.indexOf(":");
  return { archive: at ? Number(key.slice(0, at)) : null, folder: key.slice(at + 1) };
}

/** What the list asks for. */
export const queryOf = ({ archive, folder, text, kind }) => ({
  archive,
  folder: text.trim() ? "" : folder,
  text: text.trim(),
  kind,
});

/** Returns the way to a place as `{ id, label }`: `root`, then each folder down to the one shown or to that of the open file. */
export function trailOf({ folder, text, file }, root) {
  const names = (file ? folderName(file.path) : text ? "" : folder).split("/").slice(0, -1);
  return [root, ...names].map((label, i) => ({ label, id: names.slice(0, i).map((name) => name + "/").join("") }));
}

export const sameFile = (a, b) => a?.path === b?.path && a?.archive === b?.archive;

/** Returns `open` with every folder that `folder` lies in. */
function revealed(open, { archive, folder }) {
  const next = new Set(open);
  if (archive !== null) next.add(branchKey(archive, ""));
  for (let at = folder.indexOf("/"); at >= 0 && at < folder.length - 1; at = folder.indexOf("/", at + 1))
    next.add(branchKey(archive, folder.slice(0, at + 1)));
  return next;
}

/** Shows a place, leaving the places behind and ahead as they are. */
function visit(state, place) {
  const { file } = place;
  const recents = file ? [file, ...state.recents.filter((other) => !sameFile(other, file))].slice(0, RECENT) : state.recents;
  return {
    ...state,
    screen: "browse",
    place,
    marks: NO_MARKS,
    recents,
    archives: place.archive !== null || (state.archives && place.archive === state.place.archive),
    open: revealed(state.open, place),
  };
}

const sameList = (a, b) => ["archive", "folder", "text", "kind"].every((key) => a[key] === b[key]);
const samePlace = (a, b) => sameList(a, b) && sameFile(a.file, b.file);

/** Goes to a place, from which the present one can be gone back to. */
function go(state, place) {
  if (samePlace(state.place, place)) return { ...state, screen: "browse" };
  return visit({ ...state, past: [...state.past, state.place].slice(-PAST), future: [] }, place);
}

export const steps = {
  /** Forgets the last game. */
  reset: ({ grid, plugin }) => ({ ...START, grid, plugin }),

  /** Shows a game that has opened: its files, or its archives if they hold none. Settings stay in front. */
  start: (state, report, preferred) => ({
    ...state,
    [isEditing(state) ? "beforeSettings" : "screen"]: "browse",
    archives: !report.files,
    grid: preferred.grid,
  }),

  show: (state, screen) => ({ ...state, screen }),
  showSettings: (state, screen = "settings") => ({
    ...state,
    screen,
    beforeSettings: isEditing(state) ? state.beforeSettings : state.screen,
  }),
  leaveSettings: (state) => ({ ...state, screen: state.beforeSettings }),

  /** Shows the archives in the tree, or the game's folders, from where what is open is seen as the game sees it. */
  showArchives(state, archives) {
    const next = { ...state, screen: "browse", archives };
    if (archives || state.place.archive === null) return next;
    const { file } = state.place;
    return { ...go(next, { ...state.place, archive: null, kind: null, file: file && { ...file, archive: null } }), archives };
  },
  toggle(state, key) {
    const open = new Set(state.open);
    if (!open.delete(key)) open.add(key);
    return { ...state, open };
  },

  /** Shows the files of a folder, and its branch of the tree. */
  enter(state, archive, folder) {
    const next = go(state, { ...HOME, archive, folder });
    return { ...next, open: new Set(next.open).add(branchKey(archive, folder)) };
  },

  /** Opens a file of the list. */
  pick: (state, file) => go(state, { ...state.place, file }),
  /** Opens the file before or after the open one, which leaves nothing to go back to. */
  step: (state, file) => (state.place.file ? visit(state, { ...state.place, file }) : steps.pick(state, file)),
  /** Opens a file from anywhere else. The list stays if it is of a folder that holds the file, or becomes its folder's. */
  open(state, file) {
    const { archive, folder, text, kind } = state.place;
    const beside = folder && !text && !kind && file.archive === archive && file.path.startsWith(folder);
    if (beside) return steps.pick(state, file);
    return go(state, { ...HOME, archive: file.archive, folder: folderName(file.path), file });
  },
  /** Opens a file of the list that was asked for in `place`, unless the person has left it since. */
  pickFrom: (state, place, file) =>
    state.screen === "browse" && samePlace(state.place, place) ? steps.pick(state, file) : state,
  close: (state) => go(state, { ...state.place, file: null }),
  choose: (state, view) => ({ ...state, view }),

  back(state) {
    if (!state.past.length) return state;
    const past = state.past.slice(0, -1);
    return visit({ ...state, past, future: [state.place, ...state.future] }, state.past.at(-1));
  },
  forward(state) {
    if (!state.future.length) return state;
    const [next, ...future] = state.future;
    return visit({ ...state, past: [...state.past, state.place], future }, next);
  },

  /** Finds files by what is typed, below every folder. */
  find: (state, text) => ({
    ...state,
    screen: "browse",
    place: { ...state.place, text, kind: null },
    marks: NO_MARKS,
  }),
  narrow: ({ place, ...state }, kind) => ({
    ...state,
    place: { ...place, kind: place.kind === kind ? null : kind },
    marks: NO_MARKS,
  }),
  /** Opens the panel of a plugin in the place of any other, or closes it for null. It stands beside the files. */
  showPlugin: (state, plugin) => ({ ...state, plugin, screen: plugin ? "browse" : state.screen }),
  setGrid: (state, grid) => ({ ...state, grid }),

  toggleMark: (state, path, at) => ({ ...state, marks: withToggled(state.marks, path, at) }),
  /** Marks files of the list that was asked for in `place`, unless the person has left it since. */
  mark: (state, place, paths) => (samePlace(state.place, place) ? { ...state, marks: withMarked(state.marks, paths) } : state),
  markAll: (state) => ({ ...state, marks: allMarked(state.marks) }),
  unmark: (state) => ({ ...state, marks: NO_MARKS }),

  /** Goes back by one: from another screen, from marked files, from what is typed, then from the open file. */
  escape(state) {
    if (state.screen !== "browse") return { ...state, screen: "browse" };
    if (state.marks.all || state.marks.paths.size) return steps.unmark(state);
    if (state.place.text) return steps.find(state, "");
    return state.place.file ? steps.close(state) : state;
  },
};
