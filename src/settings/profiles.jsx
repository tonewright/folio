// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { Button } from "@lumen/core";
import { t } from "../i18n";
import { IconCheck, IconGamepad, IconPlus } from "../icons";
import { matches } from "../paths";

/** The games to choose from. `shown` is the profile whose settings show, and `active` the one of the open game. */
export function Profiles({ games, shown, active, choose, add }) {
  const [query, setQuery] = useState("");
  return (
    <aside className="profiles">
      <label className="lm-field">
        <input
          type="search"
          placeholder={t("Find a game")}
          aria-label={t("Find a game")}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
      </label>
      <h4>{t("Game profiles")}</h4>
      {games
        .filter((game) => matches(game.name, query))
        .map((game) => (
          <button
            key={game.id}
            className="lm-bed lm-bed--row profile"
            data-lit={game.id === shown.id ? "" : undefined}
            onClick={() => choose(game)}
          >
            <IconGamepad size={18} />
            <span>{game.name}</span>
            {game.id === active?.id && <IconCheck size={14} />}
          </button>
        ))}
      <Button leading={<IconPlus />} onClick={add}>
        {t("Add game")}
      </Button>
    </aside>
  );
}
