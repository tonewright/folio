// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { BarButton, Button, Select, Setting, SettingList, Switch } from "@lumen/core";
import { gameName, languages, t } from "../i18n";
import {
  IconArrowRight,
  IconBoxes,
  IconCheck,
  IconClose,
  IconFileCode,
  IconFolder,
  IconGamepad,
  IconKey,
  IconPlus,
  IconTrash,
} from "../icons";
import { matches } from "../paths";
import { blankGame, isComplete, withFolder } from "../state/games";
import { stored } from "../storage";
import "./settings.css";

// By `Engine` in src-tauri/src/engine.rs.
const engines = () => ({
  stock: "Unreal Engine · " + t("Default"),
  ue4: "UE 4.26 / 4.27 · 522",
  kuro: "Wuthering Waves · UE4",
});

const FILE_TYPES = {
  keyfile: { label: "AES key file", extensions: ["json", "txt", "keys"] },
  mappings: { label: "Property mappings", extensions: ["usmap"] },
};

/** Folio's settings and the game profiles. `adding` starts with an empty profile in place of the open one. */
export function Settings({
  language,
  onLanguage,
  adding,
  games,
  active,
  save,
  remove,
  exit,
}) {
  const [profile, setProfile] = useState(() => (adding || !active ? blankGame(crypto.randomUUID()) : active));
  const [packagesFirst, setPackagesFirst] = useState(() => stored("packages", true));
  const [error, setError] = useState("");
  const [confirming, setConfirming] = useState(false);
  const [query, setQuery] = useState("");
  const sample = profile.id === "sample";
  const choose = (next) => {
    setProfile(next);
    setError("");
    setConfirming(false);
  };
  const update = (key, value) => choose({ ...profile, [key]: value });
  async function pickFile(key) {
    try {
      const { label, extensions } = FILE_TYPES[key];
      const path = await open({ filters: [{ name: t(label), extensions }] });
      if (path) update(key, path);
    } catch (e) {
      setError(String(e));
    }
  }
  /** Picks a folder to add, or to put in the place of the one at `index`. */
  async function pickFolder(index) {
    try {
      const path = await open({ directory: true });
      if (path) update("folders", withFolder(profile.folders, path, index));
    } catch (e) {
      setError(String(e));
    }
  }
  const file = (key, Icon) => (
    <div className="file">
      <Icon />
      <span title={profile[key]}>{profile[key] ? profile[key].split(/[\\/]/).pop() : t("None")}</span>
      {profile[key] && (
        <BarButton label={t("Clear file")} onClick={() => update(key, "")}>
          <IconClose />
        </BarButton>
      )}
      <Button size="sm" onClick={() => pickFile(key)}>
        {profile[key] ? t("Change") : t("Choose file")}
      </Button>
    </div>
  );
  return (
    <div className="settings">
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
          .filter((game) => matches(gameName(game), query))
          .map((game) => (
            <button
              key={game.id}
              className="lm-bed lm-bed--row profile"
              data-lit={game.id === profile.id ? "" : undefined}
              onClick={() => choose(game)}
            >
              {game.id === "sample" ? <IconBoxes size={18} /> : <IconGamepad size={18} />}
              <span>{gameName(game)}</span>
              {game.id === active?.id && <IconCheck size={14} />}
            </button>
          ))}
        <Button leading={<IconPlus />} onClick={() => choose(blankGame(crypto.randomUUID()))}>
          {t("Add game")}
        </Button>
        <div className="private">{t("Profiles stay on this PC. Folio saves only the path to your key file.")}</div>
      </aside>
      <div className="sheet">
        <div className="scroll">
          <div className="section">
            <h1>{gameName(profile) || t("New game")}</h1>
            <p>{sample ? t("Sample files for testing previews.") : t("Quit the game before opening its files.")}</p>
            {!sample && (
              <>
                <div className="fields">
                  <label>
                    {t("Profile name")}
                    <div className="lm-field">
                      <input
                        aria-label={t("Profile name")}
                        maxLength="70"
                        value={profile.name}
                        onChange={(e) => update("name", e.target.value)}
                      />
                    </div>
                  </label>
                  <div className="engineField">
                    {t("Engine preset")}
                    <Select
                      className="enginePicker"
                      ariaLabel={t("Engine preset")}
                      value={profile.engine}
                      options={Object.entries(engines()).map(([value, label]) => ({ value, label }))}
                      onChange={(id) => update("engine", id)}
                    />
                  </div>
                </div>
                <div className="folderHead">
                  <b>{t("Archive folders")}</b>
                  <Button leading={<IconPlus />} size="sm" onClick={() => pickFolder()}>
                    {t("Add folder")}
                  </Button>
                </div>
                <p>{t("Add folders with .pak or .utoc files. Later folders take priority.")}</p>
                {profile.folders.map((path, i) => (
                  <div className="folder" key={path}>
                    <IconFolder />
                    <span>{path}</span>
                    <BarButton label={t("Change folder")} onClick={() => pickFolder(i)}>
                      <IconArrowRight />
                    </BarButton>
                    <BarButton
                      label={t("Remove folder")}
                      onClick={() =>
                        update(
                          "folders",
                          profile.folders.filter((folder) => folder !== path),
                        )
                      }
                    >
                      <IconClose />
                    </BarButton>
                  </div>
                ))}
                <SettingList>
                  <Setting
                    label={t("AES key file")}
                    hint={t("A .json key list, or one hex key per line.")}
                    control={file("keyfile", IconKey)}
                  />
                  <Setting
                    label={t("Property mappings")}
                    hint={t("Use the .usmap for this game version.")}
                    control={file("mappings", IconFileCode)}
                  />
                  <Setting
                    label={t("Game process")}
                    hint={t("Pause file access while this process runs.")}
                    control={
                      <div className="lm-field">
                        <input
                          aria-label={t("Game process")}
                          value={profile.process}
                          onChange={(e) => update("process", e.target.value)}
                          placeholder={t("Optional .exe name")}
                        />
                      </div>
                    }
                  />
                </SettingList>
              </>
            )}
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
              label={t("Show packages first")}
              hint={t("Show all files if no packages are available.")}
              control={<Switch label={t("Show packages first")} checked={packagesFirst} onChange={setPackagesFirst} />}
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
            onClick={() => save({ ...profile, name: profile.name.trim() }, packagesFirst)}
          >
            {t("Save and open")}
          </Button>
        </footer>
      </div>
    </div>
  );
}
