// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useMemo, useRef, useState } from "react";
import { closeGame, findGames, findSample, mountGame } from "../backend/backend";
import { store, stored } from "../storage";
import { withFolders, withFound, withGame, withoutGame } from "./games";
import { opener } from "./opener";

const CLOSED = { report: null, busy: false, error: "" };

/**
 * The games and the one that is open. `onReset` runs as a game closes, and `onOpen` with the report of one that opened.
 *
 * `active` is the last game asked for, and `report` is null unless it is open. `id` tells one opening from the next.
 */
export function useSession({ onReset, onOpen }) {
  const [sample, setSample] = useState(null);
  const [saved, setSaved] = useState(() => stored("games", []));
  const [active, setActive] = useState(null);
  const [state, setState] = useState(CLOSED);
  const id = useRef(0);

  const open = useMemo(
    () =>
      opener(mountGame, ({ report, error }) => {
        if (report) onOpen(report);
        setState({ ...CLOSED, report: report ?? null, error: error ?? "" });
      }),
    [],
  );
  function reset(next) {
    id.current += 1;
    onReset();
    setState(next);
  }
  function mount(game) {
    setActive(game);
    reset({ ...CLOSED, busy: true });
    open(game);
  }
  async function close() {
    await closeGame();
    reset(CLOSED);
  }

  useEffect(() => {
    findSample()
      .then((game) => {
        setSample(game);
        mount(game);
      })
      .catch((error) => setState({ ...CLOSED, error: String(error) }));
    findGames()
      .then((found) => {
        const held = stored("games", null);
        // Games are added until one is stored. From then on the list is the person's own.
        const all = held ? withFolders(held, found) : withFound([], found);
        if (all.length) change(all);
      })
      .catch(() => {});
  }, []);

  function change(next) {
    store("games", next);
    setSaved(next);
  }
  return {
    ...state,
    id: id.current,
    /** The sample, which is never stored, and the person's own. */
    games: sample ? [sample, ...saved] : saved,
    active,
    mount,
    close,
    /** Stores a game, new or changed, and opens it. */
    save(game) {
      if (game.id !== sample?.id) change(withGame(saved, game));
      mount(game);
    },
    /** Forgets a game. If it was the active one, another opens. */
    remove(gameId) {
      const next = withoutGame(saved, gameId);
      change(next);
      if (gameId !== active?.id) return;
      const other = sample ?? next[0];
      if (other) mount(other);
      else {
        setActive(null);
        close();
      }
    },
  };
}
