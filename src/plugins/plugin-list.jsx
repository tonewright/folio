// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect, useRef, useState } from "react";
import { BarButton, Button, Setting, SettingList, Switch } from "@lumen/core";
import { showFolder } from "../backend/backend";
import { t } from "../i18n";
import { IconPlus, IconTrash } from "../icons";
import { Problem } from "../parts/failure";
import { EXTENSION } from "./use-plugins";
import { wordsOf } from "./words";
import "./plugin-list.css";

function Plugin({ plugin, plugins }) {
  const { id, manifest, problem, changed, on, own } = plugin;
  const [confirming, setConfirming] = useState(false);
  const { name, description } = manifest ? wordsOf(manifest) : { name: id };
  return (
    <Setting
      label={name}
      hint={
        <>
          {manifest && [manifest.version, manifest.author, description].filter(Boolean).join(" · ")}
          {problem && <Problem fault={problem} />}
          {changed && <span className="problem">{t("Turned off because its files changed.")}</span>}
          {own && <span>{t("In development")}</span>}
        </>
      }
      control={
        !own && (
          <div className="pluginControl">
            {confirming ? (
              <Button size="sm" variant="danger-fill" onClick={() => plugins.remove(id)} onBlur={() => setConfirming(false)} autoFocus>
                {t("Confirm removal")}
              </Button>
            ) : (
              <BarButton label={t("Remove #", name)} onClick={() => setConfirming(true)}>
                <IconTrash />
              </BarButton>
            )}
            {manifest && <Switch label={name} checked={on} onChange={(on) => (on ? plugins.turnOn(plugin) : plugins.turnOff(id))} />}
          </div>
        )
      }
    />
  );
}

/** The plugins on this PC, to turn on and off, and the ways to add one. `pick` is that of `usePick`, and `sought` scrolls to it. */
export function PluginList({ plugins, pick, sought }) {
  const head = useRef();
  useLayoutEffect(() => {
    if (sought) head.current.scrollIntoView();
  }, []);
  const { folder, opens, error } = plugins;
  const add = () => pick({ filters: [{ name: t("Plugin"), extensions: [EXTENSION] }] }, plugins.offer);
  return (
    <section className="pluginList">
      <div ref={head} className="pluginHead">
        <h4>{t("Plugins")}</h4>
        <Button size="sm" disabled={!folder} onClick={() => showFolder(folder)}>
          {t("Show folder")}
        </Button>
        <Button size="sm" leading={<IconPlus />} onClick={add}>
          {t("Add plugin")}
        </Button>
      </div>
      {error && <Problem fault={error} />}
      <SettingList>
        {plugins.plugins.map((plugin) => (
          <Plugin key={plugin.id} plugin={plugin} plugins={plugins} />
        ))}
        {opens !== null && (
          <Setting
            label={t("Open .folioplugin files with Folio")}
            control={<Switch label={t("Open .folioplugin files with Folio")} checked={opens} onChange={plugins.setOpens} />}
          />
        )}
      </SettingList>
    </section>
  );
}
