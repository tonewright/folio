// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { readMaterial } from "../../backend/backend";
import { Thumbnail, useThumbnails } from "../../browse/thumbnail";
import { t } from "../../i18n";
import { Notice } from "../../parts/notice";
import { shortName } from "../../paths";
import { PackageLink } from "../link";
import { Loaded } from "../loaded";
import "./material.css";

function Textures({ session, textures, act }) {
  const fileOf = ({ texture }) => texture?.path && { path: texture.path, archive: null };
  const thumbnail = useThumbnails(session, textures.map(fileOf).filter(Boolean));
  return (
    <div className="swatches">
      {textures.map((bound, i) => {
        const file = fileOf(bound);
        return (
          <button key={i} type="button" disabled={!file} title={bound.texture?.name} onClick={() => act.open(file)}>
            <Thumbnail item={file ? thumbnail(file) : null} />
            <b>{bound.name}</b>
            <small>{bound.texture ? shortName(bound.texture.name) : t("None")}</small>
          </button>
        );
      })}
    </div>
  );
}

/** What a material sets: its textures as pictures, its colours, its numbers and its switches, and its parent. */
export function MaterialView({ session, file, act }) {
  const section = (title, content) => (
    <section>
      <h4>{title}</h4>
      {content}
    </section>
  );
  const row = (name, value) => (
    <div className="parameter" key={name}>
      <span>{name}</span>
      <span>{value}</span>
    </div>
  );
  return (
    <Loaded session={session} file={file} load={readMaterial}>
      {({ parent, textures, colours, numbers, switches }) => {
        const values = [
          ...colours.map(({ name, colour, stated }) =>
            row(
              name,
              <>
                <i className="swatch" style={{ background: `rgb(${colour.slice(0, 3)})` }} />
                {stated.join(", ")}
              </>,
            ),
          ),
          ...numbers.map(({ name, value }) => row(name, value)),
          ...switches.map(({ name, on }) => row(name, t(on ? "On" : "Off"))),
        ];
        return (
          <div className="material">
            {textures.length > 0 &&
              section(t("Textures"), <Textures session={session} textures={textures} act={act} />)}
            {values.length > 0 && section(t("Colours and numbers"), values)}
            {parent && section(t("Parent"), <PackageLink link={parent} act={act} />)}
            {!parent && !textures.length && !values.length && (
              <Notice title={t("Nothing set here")} hint={t("Its properties may say more.")} />
            )}
          </div>
        );
      }}
    </Loaded>
  );
}
