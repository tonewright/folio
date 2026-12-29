// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { Button, Select, Setting } from "@lumen/core";
import { findPresets } from "../backend/backend";
import { languages, reason, t } from "../i18n";
import { IconTrash } from "../icons";
import { ShowLog } from "../parts/failure";
import { usePick } from "../parts/pick";
import { PluginList } from "../plugins/plugin-list";
import { blankGame, isComplete } from "../state/games";
import { ProfileFields } from "./profile-fields";
import { Profiles } from "./profiles";
import "./settings.css";

const blank = () => blankGame(crypto.randomUUID());

/**
 * Folio's settings and the game profiles. `adding` starts with an empty profile in place of a game's, and
 * `toPlugins` at the plugins.
 */
export function Settings({ language, onLanguage, adding, toPlugins, games, active, save, remove, plugins, exit }) {
  const [profile, setProfile] = useState(() => (adding ? blank() : (games.find((game) => game.id === active?.id) ?? games[0] ?? blank())));
  const [confirming, setConfirming] = useState(false);
  const [presets, setPresets] = useState([]);
  const { pick, error, forget } = usePick();
  useEffect(() => void findPresets().then(setPresets), []);
  const choose = (next) => {
    setProfile(next);
    forget();
    setConfirming(false);
  };
  const update = (fields) => choose({ ...profile, ...fields });
  return (
    <div className="settings">
      <Profiles games={games} shown={profile} active={active} choose={choose} add={() => choose(blank())} />
      <div className="sheet">
        <div className="scroll">
          <div className="section">
            <h1>{profile.name || t("New game")}</h1>
            <p>{t("Quit the game before opening its files.")}</p>
            <ProfileFields presets={presets} profile={profile} update={update} pick={pick} />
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
            <Setting
              label={t("Log")}
              hint={t("What went wrong, for a report. It holds no keys and stays on this PC.")}
              control={<ShowLog size="sm" />}
            />
            <PluginList plugins={plugins} pick={pick} sought={toPlugins} />
          </div>
        </div>
        <footer className="actions">
          {games.some((game) => game.id === profile.id) && (
            <Button
              variant={confirming ? "danger-fill" : "danger"}
              leading={<IconTrash />}
              onClick={() => (confirming ? remove(profile.id) : setConfirming(true))}
            >
              {confirming ? t("Confirm removal") : t("Remove profile")}
            </Button>
          )}
          <span role="alert">{reason(error)}</span>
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
