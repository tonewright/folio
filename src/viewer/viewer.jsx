// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { Capsule } from "@lumen/core";
import { count, t } from "../i18n";
import { Picture } from "../parts/picture";
import { fileName } from "../paths";
import { Inspector } from "./inspector";
import { Model } from "./model";
import { PreviewSkeleton } from "./skeleton";
import "./viewer.css";

const CHANNELS = ["RGB", "R", "G", "B", "A"].map((id) => ({ id, label: id }));

function Texture({ item }) {
  const [channel, setChannel] = useState("RGB");
  return (
    <div className="visual texture">
      <Picture item={item} channel={channel} />
      <div className="mode">
        <Capsule items={CHANNELS} active={channel} onSelect={setChannel} ariaLabel={t("Channel")} />
      </div>
    </div>
  );
}

/** The first bytes of a file: as text, or as hexadecimal if they hold control characters that text does not. */
function FileStart({ item }) {
  const { bytes } = item;
  const text = new TextDecoder().decode(bytes);
  const hex = () => Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join(" ");
  return (
    <div className="text">
      <h4>
        {t("Preview")} · {count(bytes.length)} B
      </h4>
      <pre>{/[\x00-\x08\x0e-\x1f]/.test(text) ? hex() : text}</pre>
    </div>
  );
}

function ObjectList({ objects }) {
  return (
    <div className="text">
      <h4>{t("Objects")}</h4>
      {objects.map((object, i) => (
        <div key={i}>{object}</div>
      ))}
    </div>
  );
}

function Caption({ path, item }) {
  const { Dimensions, Format, Triangles } = item.info;
  return (
    <div className="caption">
      <div>
        <h2>{fileName(path)}</h2>
        <p>
          {t(item.kind)} · {Triangles === undefined ? `${Dimensions} · ${Format}` : `${t("Triangles")} ${count(Triangles)}`}
        </p>
      </div>
    </div>
  );
}

/** One open file. The inspector always shows beside a file that has no picture. */
export function Viewer({ path, item, open, inspect }) {
  const mesh = item.kind.endsWith("mesh");
  const picture = mesh || item.kind === "Texture";
  function content() {
    if (mesh) return <Model bytes={item.bytes} />;
    if (picture) return <Texture item={item} />;
    return item.kind === "File" ? <FileStart item={item} /> : <ObjectList objects={item.objects} />;
  }
  return (
    <div className="subject">
      {(inspect || !picture) && <Inspector path={path} item={item} open={open} />}
      <div className="center">
        {content()}
        {!inspect && picture && <Caption path={path} item={item} />}
      </div>
    </div>
  );
}

export const ViewerLoading = () => (
  <div className="previewStage">
    <PreviewSkeleton />
  </div>
);
