// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Button } from "@lumen/core";
import { t } from "../i18n";
import { IconGamepad, IconPlus } from "../icons";
import { Notice } from "../parts/notice";
import "./start.css";

/** What shows until a game is chosen. */
export function Start({ games, choose, add }) {
  if (!games.length)
    return (
      <Notice title={t("No games yet")} hint={t("Add yours by choosing the folder with its .pak or .utoc files.")}>
        <Button variant="accent" leading={<IconPlus />} onClick={add}>
          {t("Add game")}
        </Button>
      </Notice>
    );
  return (
    <Notice title={t("Choose a game")} hint={t("Quit the game before opening its files.")}>
      <div className="startGames">
        {games.map((game) => (
          <button key={game.id} type="button" className="lm-bed lm-bed--row" onClick={() => choose(game)}>
            <IconGamepad size={18} />
            {game.name}
          </button>
        ))}
      </div>
      <Button leading={<IconPlus />} onClick={add}>
        {t("Add game")}
      </Button>
    </Notice>
  );
}
