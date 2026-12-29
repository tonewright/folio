// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { BarButton, Button, Select, Setting, SettingList } from "@lumen/core";
import { t } from "../i18n";
import { IconArrowRight, IconClose, IconFileCode, IconFolder, IconKey, IconPlus } from "../icons";
import { withFolder, withPreset } from "../state/games";
import { ENGINES } from "./engines";

/** The file that a profile names under `name`, with buttons to choose or clear it. `type` is what the engine says of it. */
function Chosen({ name, type, Icon, profile, update, pick }) {
  const path = profile[name];
  const { label, extensions } = type;
  const choose = () => pick({ filters: [{ name: t(label), extensions }] }, (path) => update({ [name]: path }));
  return (
    <div className="file">
      <Icon />
      <span title={path}>{path ? path.split(/[\\/]/).pop() : t("None")}</span>
      {path && (
        <BarButton label={t("Remove file")} onClick={() => update({ [name]: "" })}>
          <IconClose />
        </BarButton>
      )}
      <Button size="sm" onClick={choose}>
        {path ? t("Change") : t("Choose file")}
      </Button>
    </div>
  );
}

/**
 * What Folio needs to open a game. `presets` are those of the engines, `update(fields)` changes some fields of the profile,
 * and `pick` is that of `usePick`.
 */
export function ProfileFields({ presets, profile, update, pick }) {
  const { engine } = presets.find((preset) => preset.id === profile.engine) ?? {};
  const { folders, ...files } = ENGINES[engine] ?? ENGINES.unreal;
  const file = (name, Icon) => (
    <Setting
      label={t(files[name].label)}
      hint={t(files[name].hint)}
      control={<Chosen name={name} type={files[name]} Icon={Icon} profile={profile} update={update} pick={pick} />}
    />
  );
  /** Picks a folder to add, or to put in the place of the one at `index`. */
  const pickFolder = (index) =>
    pick({ directory: true }, (path) => update({ folders: withFolder(profile.folders, path, index) }));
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
              onChange={(e) => update({ name: e.target.value })}
            />
          </div>
        </label>
        <div className="engineField">
          {t("Engine preset")}
          <Select
            className="enginePicker"
            ariaLabel={t("Engine preset")}
            value={profile.engine}
            options={presets.map(({ id, name }) => ({ value: id, label: t(name) }))}
            onChange={(id) => update(withPreset(profile, id, presets))}
          />
        </div>
      </div>
      <div className="folderHead">
        <b>{t("Archive folders")}</b>
        <Button leading={<IconPlus />} size="sm" onClick={() => pickFolder()}>
          {t("Add folder")}
        </Button>
      </div>
      <p>{t(folders.hint)}</p>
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
              update({ folders: profile.folders.filter((folder) => folder !== path) })
            }
          >
            <IconClose />
          </BarButton>
        </div>
      ))}
      <SettingList>
        {file("keyfile", IconKey)}
        {file("mappings", IconFileCode)}
        <Setting
          label={t("Game process")}
          hint={t("The name of the game’s .exe. Folio reads nothing while it runs.")}
          control={
            <div className="lm-field">
              <input
                aria-label={t("Game process")}
                value={profile.process}
                onChange={(e) => update({ process: e.target.value })}
                placeholder={t("Optional")}
              />
            </div>
          }
        />
      </SettingList>
    </>
  );
}
