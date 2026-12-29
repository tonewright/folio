// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useMemo, useRef, useState } from "react";
import { closeGame, findGames, mountGame } from "../backend/backend";
import { store, stored } from "../storage";
import { withFolders, withFound, withGame, withoutGame } from "./games";
import { opener } from "./opener";

const CLOSED = { report: null, busy: false, error: null };

/**
 * The games and the one that is open. `onReset` runs as a game closes, and `onOpen` with the report of one that opened.
 *
 * `active` is the last game asked for, and `report` is null unless it is open. `id` tells one opening from the next. While
 * `finding`, games of this PC may still be added.
 */
export function useSession({ onReset, onOpen }) {
  const [saved, setSaved] = useState(() => stored("games", []));
  const [active, setActive] = useState(null);
  const [finding, setFinding] = useState(true);
  const [state, setState] = useState(CLOSED);
  const id = useRef(0);

  const open = useMemo(
    () =>
      opener((game) => (game ? mountGame(game) : closeGame()), ({ report, error }) => {
        if (report) onOpen(report);
        setState({ ...CLOSED, report: report ?? null, error: error ?? null });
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
    store("last", game.id);
    reset({ ...CLOSED, busy: true });
    open(game);
  }
  function close() {
    store("last", null);
    reset(CLOSED);
    open(null);
  }

  useEffect(() => {
    const last = saved.find((game) => game.id === stored("last", null));
    if (last) mount(last);
    findGames()
      .then((found) => {
        // The person may have added one since.
        const held = stored("games", []);
        // Games are added while there are none. From then on the list is the person's own.
        const all = saved.length ? withFolders(held, found) : withFound(held, found);
        if (all.length) change(all);
      })
      .catch(() => {})
      .finally(() => setFinding(false));
  }, []);

  function change(next) {
    store("games", next);
    setSaved(next);
  }
  return {
    ...state,
    id: id.current,
    games: saved,
    active,
    finding,
    mount,
    close,
    /** Stores a game, new or changed, and opens it. */
    save(game) {
      change(withGame(saved, game));
      mount(game);
    },
    /** Forgets a game, and closes it if it was the active one. */
    remove(gameId) {
      change(withoutGame(saved, gameId));
      if (gameId !== active?.id) return;
      setActive(null);
      close();
    },
  };
}
