// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef, useState } from "react";
import { BarButton } from "@lumen/core";
import { t } from "../i18n";
import { IconPuzzle, IconSettings } from "../icons";
import { Menu } from "../parts/menu";
import { wordsOf } from "./words";
import "./plugin-menu.css";

/**
 * The button of the bar that lists the plugins that are on. `open` is the id of the one whose panel shows, or null. `show(id)`
 * shows another in its place, or none for null, and `manage` leads to the settings.
 */
export function PluginMenu({ running, open, show, manage }) {
  const [under, setUnder] = useState(null);
  const button = useRef();
  // A press on the button closes the menu before the click arrives, which must not open it again.
  const closing = useRef(false);
  const toggle = () => {
    if (!closing.current) setUnder(button.current.getBoundingClientRect());
    closing.current = false;
  };
  const items = [
    ...running.map(({ id, manifest }) => ({
      key: id,
      Icon: IconPuzzle,
      label: wordsOf(manifest).name,
      on: id === open,
      run: () => show(id === open ? null : id),
    })),
    { key: "", Icon: IconSettings, label: t("Manage plugins"), apart: running.length > 0, run: manage },
  ];
  return (
    <>
      <span ref={button} className="pluginButton" onPointerDown={() => (closing.current = !!under)}>
        <BarButton label={t("Plugins")} pressed={!!open} onClick={toggle}>
          <IconPuzzle />
        </BarButton>
      </span>
      {under && <Menu under={under} label={t("Plugins")} title={t("Plugins")} items={items} close={() => setUnder(null)} />}
    </>
  );
}
