// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Button, Capsule } from "@lumen/core";
import { t } from "../i18n";
import { usePick } from "../parts/pick";
import "./options.css";

const PICTURES = ["png", "dds"].map((id) => ({ id, label: id.toUpperCase() }));

/** Where files are extracted to, and as what. */
export function Options({ options, setOption }) {
  const { to, format, textures } = options;
  const { pick, error } = usePick();
  const choose = () => pick({ directory: true, defaultPath: to || undefined }, (path) => setOption("to", path));
  const choice = (name, label, items) => (
    <Capsule inset ariaLabel={label} items={items} active={options[name]} onSelect={(id) => setOption(name, id)} />
  );
  return (
    <div className="extractOptions">
      <section>
        <h4>{t("Save to")}</h4>
        <div>
          <div className="target">
            <span title={to} data-none={!to || undefined}>
              {to || t("No folder chosen")}
            </span>
            <Button size="sm" onClick={choose}>
              {to ? t("Change") : t("Choose")}
            </Button>
          </div>
          {error && <p role="alert">{error}</p>}
        </div>
      </section>
      <section>
        <h4>{t("Format")}</h4>
        <div>
          {choice("format", t("Format"), [
            { id: "ready", label: t("Ready to use") },
            { id: "original", label: t("Original files") },
          ])}
          <p>
            {format === "ready"
              ? t("Textures as pictures, models as .glb with bones and textures, everything else as JSON.")
              : t("The game’s own files, unchanged.")}
          </p>
        </div>
      </section>
      {format === "ready" && (
        <section>
          <h4>{t("Textures")}</h4>
          <div>
            {choice("textures", t("Textures"), PICTURES)}
            <p>{textures === "png" ? t("Opens anywhere.") : t("The texture as the game stores it, in every size. Faster to extract.")}</p>
          </div>
        </section>
      )}
    </div>
  );
}
