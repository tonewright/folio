// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { isMarked } from "../src/state/marks.js";
import { branchKey, branchOf, queryOf, START, steps, trailOf } from "../src/state/browser.js";

/** Returns the state after each step, given as its name and what it takes. */
const after = (...taken) => taken.reduce((state, [name, ...args]) => steps[name](state, ...args), START);
const file = (path, archive = null) => ({ path, archive });
const [a, b] = [file("Game/Art/a"), file("Game/Art/b")];
/** Returns the archive, the folder and the path of the open file. */
const place = ({ place }) => [place.archive, place.folder, place.file?.path];

test("a file opens beside the list if its folder holds it, and otherwise beside its own folder's", () => {
  assert.deepEqual(place(after(["enter", null, "Game/"], ["open", a])), [null, "Game/", "Game/Art/a"]);
  assert.deepEqual(place(after(["open", a])), [null, "Game/Art/", "Game/Art/a"]);
  assert.deepEqual(place(after(["enter", null, "Engine/"], ["open", a])), [null, "Game/Art/", "Game/Art/a"]);
  assert.deepEqual(place(after(["open", file("Game/Art/a", 2)])), [2, "Game/Art/", "Game/Art/a"]);
});

test("a file of the list leaves the list as it is, and going back restores what was searched for", () => {
  const found = after(["enter", null, "Engine/"], ["find", "a"], ["pick", a]);
  assert.deepEqual([...place(found), found.place.text], [null, "Engine/", "Game/Art/a", "a"]);
  const linked = steps.open(found, b);
  assert.deepEqual([...place(linked), linked.place.text], [null, "Game/Art/", "Game/Art/b", ""]);
  assert.equal(steps.back(linked).place.text, "a");
});

test("back and forward go through folders and files, and a new place drops those ahead", () => {
  const state = after(["enter", null, "Game/Art/"], ["open", a], ["open", b]);
  const twice = steps.back(steps.back(state));
  assert.deepEqual(place(twice), [null, "Game/Art/", undefined]);
  assert.deepEqual(place(steps.forward(twice)), [null, "Game/Art/", "Game/Art/a"]);
  assert.equal(steps.enter(twice, null, "Engine/").future.length, 0);
  assert.equal(steps.back(START), START);
  assert.equal(steps.forward(state), state);
});

test("stepping through a list leaves nothing to go back to", () => {
  const state = after(["enter", null, "Game/Art/"], ["step", a], ["step", b], ["step", a]);
  assert.deepEqual([place(state)[2], place(steps.back(state))[2]], ["Game/Art/a", undefined]);
});

test("the same place twice is one place", () => {
  assert.equal(after(["open", a], ["open", a]).past.length, 1);
});

test("recent files are listed once, latest first", () => {
  const paths = after(["open", a], ["open", b], ["open", a], ["open", file("Game/Art/a", 1)]).recents;
  assert.deepEqual(paths, [file("Game/Art/a", 1), a, b]);
});

test("going to a place opens the branches it lies in, and the archives' tree for one in an archive", () => {
  const inGame = after(["open", a]);
  assert.deepEqual([...inGame.open], [branchKey(null, "Game/")]);
  assert.equal(inGame.archives, false);
  const inArchive = after(["enter", 3, "Game/Art/Old/"]);
  assert.deepEqual([...inArchive.open], ["", "Game/", "Game/Art/", "Game/Art/Old/"].map((folder) => branchKey(3, folder)));
  assert.deepEqual([...inArchive.open].map(branchOf).at(-1), { archive: 3, folder: "Game/Art/Old/" });
  assert.deepEqual(branchOf(branchKey(null, "")), { archive: null, folder: "" });
  assert.equal(inArchive.archives, true);
  assert.deepEqual([...steps.toggle(inGame, branchKey(null, "Game/")).open], []);
});

test("the game's folders show the open file as the game sees it", () => {
  const state = after(["open", file("Game/Art/a", 1)], ["showArchives", false]);
  assert.deepEqual([state.archives, state.place.file], [false, a]);
  assert.equal(after(["open", a], ["showArchives", true]).place.file, a);
  assert.equal(after(["enter", 1, ""], ["narrow", "mesh"], ["showArchives", false]).place.kind, null);
});

test("what is typed searches every folder of the archive, and a kind narrows it", () => {
  const state = after(["enter", 1, "Game/"], ["narrow", "mesh"]);
  assert.deepEqual(queryOf(state.place), { archive: 1, folder: "Game/", text: "", kind: "mesh" });
  assert.deepEqual(queryOf(steps.find(state, " jade ").place), { archive: 1, folder: "", text: "jade", kind: null });
  assert.equal(steps.narrow(state, "mesh").place.kind, null);
});

test("escape leaves the screen, then what is typed, then the file", () => {
  let state = after(["open", a], ["find", "x"], ["show", "recent"]);
  state = steps.escape(state);
  assert.deepEqual([state.screen, state.place.text], ["browse", "x"]);
  state = steps.escape(state);
  assert.deepEqual([state.place.text, state.place.file], ["", a]);
  state = steps.escape(state);
  assert.equal(state.place.file, null);
  assert.equal(steps.escape(state), state);
});

test("marked files last until another list or file shows, and escape takes the marks first", () => {
  const state = after(["enter", null, "Game/Art/"], ["toggleMark", a.path, 0]);
  const isKept = ({ marks }) => isMarked(marks, a.path);
  assert.ok(isKept(steps.setGrid(steps.toggle(state, branchKey(null, "Game/")), false)));
  for (const next of [
    steps.pick(state, b),
    steps.find(state, "x"),
    steps.narrow(state, "mesh"),
    steps.enter(state, null, "Game/"),
    steps.escape(state),
  ])
    assert.ok(!isKept(next));
  assert.equal(steps.escape(state).place.folder, "Game/Art/");
});

test("files asked for in a place are marked only while the person is there", () => {
  const state = after(["enter", null, "Game/Art/"]);
  assert.ok(isMarked(steps.mark(state, state.place, [a.path]).marks, a.path));
  assert.equal(steps.mark(state, START.place, [a.path]), state);
});

test("the trail leads to the folder that shows, or to that of the open file", () => {
  const trail = (...taken) => trailOf(after(...taken).place, "Game").map(({ id, label }) => id + " " + label);
  assert.deepEqual(trail(["enter", null, "A/B/"]), [" Game", "A/ A", "A/B/ B"]);
  assert.deepEqual(trail(["enter", null, "A/"], ["find", "a"]), [" Game"]);
  assert.deepEqual(trail(["open", a]), [" Game", "Game/ Game", "Game/Art/ Art"]);
});

test("settings return to the screen they were opened from, however often they switch", () => {
  const state = after(["show", "recent"], ["showSettings"], ["showSettings", "new"]);
  assert.deepEqual([state.screen, steps.leaveSettings(state).screen], ["new", "recent"]);
});

test("a game that opens behind the settings waits there, and one without files shows its archives", () => {
  const report = { files: 0 };
  const state = after(["show", "recent"], ["showSettings"], ["start", report, { grid: false }]);
  assert.deepEqual([state.screen, steps.leaveSettings(state).screen], ["settings", "browse"]);
  assert.deepEqual([state.archives, state.grid], [true, false]);
});

test("a file asked for in a place opens only while the person is there", () => {
  const { place: asked } = START;
  assert.equal(after(["pickFrom", asked, a]).place.file, a);
  assert.equal(after(["enter", null, "Game/"], ["pickFrom", asked, a]).place.file, null);
  assert.equal(after(["show", "recent"], ["pickFrom", asked, a]).screen, "recent");
});

test("one plugin shows at a time, beside the files, and stays as they change", () => {
  let state = steps.showPlugin({ ...START, screen: "queue" }, "hashes");
  assert.deepEqual([state.plugin, state.screen], ["hashes", "browse"]);
  state = steps.pick(steps.showPlugin(state, "parts"), { path: "a.uasset", archive: null });
  assert.equal(state.plugin, "parts");
  state = steps.showPlugin({ ...state, screen: "recent" }, null);
  assert.deepEqual([state.plugin, state.screen], [null, "recent"]);
});
