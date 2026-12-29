// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { BarButton, Button, Select, Setting, SettingList } from "@lumen/core";
import { t } from "../i18n";
import { IconArrowRight, IconClose, IconFileCode, IconFolder, IconKey, IconPlus } from "../icons";
import { withFolder } from "../state/games";

// By `Engine` in src-tauri/src/engine.rs.
const engines = () => ({
  stock: t("Most Unreal Engine games"),
  ue4: "Unreal Engine 4.26 / 4.27",
  kuro: "Wuthering Waves",
});

const FILE_TYPES = {
  keyfile: { label: "AES key file", extensions: ["json", "txt", "keys"] },
  mappings: { label: "Property mappings", extensions: ["usmap"] },
};

/** The file that a profile names under `name`, with buttons to choose or clear it. */
function Chosen({ name, Icon, profile, update, pick }) {
  const path = profile[name];
  const { label, extensions } = FILE_TYPES[name];
  const choose = () => pick({ filters: [{ name: t(label), extensions }] }, (path) => update(name, path));
  return (
    <div className="file">
      <Icon />
      <span title={path}>{path ? path.split(/[\\/]/).pop() : t("None")}</span>
      {path && (
        <BarButton label={t("Remove file")} onClick={() => update(name, "")}>
          <IconClose />
        </BarButton>
      )}
      <Button size="sm" onClick={choose}>
        {path ? t("Change") : t("Choose file")}
      </Button>
    </div>
  );
}

/** What Folio needs to open a game. `update(key, value)` changes one field, and `pick` is that of `usePick`. */
export function ProfileFields({ profile, update, pick }) {
  const chosen = { profile, update, pick };
  /** Picks a folder to add, or to put in the place of the one at `index`. */
  const pickFolder = (index) =>
    pick({ directory: true }, (path) => update("folders", withFolder(profile.folders, path, index)));
  return (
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
      <p>{t("Add folders with .pak or .utoc files. The folders inside them are read too. Later folders take priority.")}</p>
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
          control={<Chosen name="keyfile" Icon={IconKey} {...chosen} />}
        />
        <Setting
          label={t("Property mappings")}
          hint={t("A .usmap file for this version of the game. Most Unreal Engine 5 games need one.")}
          control={<Chosen name="mappings" Icon={IconFileCode} {...chosen} />}
        />
        <Setting
          label={t("Game process")}
          hint={t("The name of the game’s .exe. Folio reads nothing while it runs.")}
          control={
            <div className="lm-field">
              <input
                aria-label={t("Game process")}
                value={profile.process}
                onChange={(e) => update("process", e.target.value)}
                placeholder={t("Optional")}
              />
            </div>
          }
        />
      </SettingList>
    </>
  );
}
