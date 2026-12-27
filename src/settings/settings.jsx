// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { Button, Select, Setting } from "@lumen/core";
import { gameName, languages, t } from "../i18n";
import { IconTrash } from "../icons";
import { usePick } from "../parts/pick";
import { blankGame, isComplete } from "../state/games";
import { ProfileFields } from "./profile-fields";
import { Profiles } from "./profiles";
import "./settings.css";

const blank = () => blankGame(crypto.randomUUID());

/** Folio's settings and the game profiles. `adding` starts with an empty profile in place of the open one. */
export function Settings({ language, onLanguage, adding, games, active, save, remove, exit }) {
  const [profile, setProfile] = useState(() => (adding || !active ? blank() : active));
  const [confirming, setConfirming] = useState(false);
  const { pick, error, forget } = usePick();
  const sample = profile.id === "sample";
  const choose = (next) => {
    setProfile(next);
    forget();
    setConfirming(false);
  };
  const update = (key, value) => choose({ ...profile, [key]: value });
  return (
    <div className="settings">
      <Profiles games={games} shown={profile} active={active} choose={choose} add={() => choose(blank())} />
      <div className="sheet">
        <div className="scroll">
          <div className="section">
            <h1>{gameName(profile) || t("New game")}</h1>
            <p>{sample ? t("Sample files for testing previews.") : t("Quit the game before opening its files.")}</p>
            {!sample && <ProfileFields profile={profile} update={update} pick={pick} />}
            <h4>Folio</h4>
            <Setting
              label={t("Language")}
              control={
                <Select
                  className="languagePicker"
                  ariaLabel={t("Language")}
                  options={languages}
                  value={language}
                  onChange={onLanguage}
                />
              }
            />
          </div>
        </div>
        <footer className="actions">
          {!sample && games.some((game) => game.id === profile.id) && (
            <Button
              variant={confirming ? "danger-fill" : "danger"}
              leading={<IconTrash />}
              onClick={() => (confirming ? remove(profile.id) : setConfirming(true))}
            >
              {confirming ? t("Confirm removal") : t("Remove profile")}
            </Button>
          )}
          <span role="alert">{error}</span>
          <Button onClick={exit}>{t("Cancel")}</Button>
          <Button
            variant="accent"
            disabled={!isComplete(profile)}
            onClick={() => save({ ...profile, name: profile.name.trim() })}
          >
            {t("Save and open")}
          </Button>
        </footer>
      </div>
    </div>
  );
}
