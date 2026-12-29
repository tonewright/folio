// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef, useState } from "react";
import { BarButton, Button, Capsule, Skeleton, Slider, ToolBar, ToolBarGap, ToolName } from "@lumen/core";
import { keyOf } from "../../backend/answer";
import { note, readModel } from "../../backend/backend";
import { faultOf } from "../../faults";
import { count, percent, reason, t } from "../../i18n";
import { IconPlay, IconScan, IconSun } from "../../icons";
import { Facts, Loaded } from "../loaded";
import { PreviewSkeleton } from "../skeleton";
import { Unavailable } from "../unavailable";
import { usePartners } from "./partners";
import { Player } from "./player";
import { draw, MODES, WIRED } from "./scene";
import "./stage.css";

/**
 * The model `item`, read from `file`, to turn. It plays the file `animation` if there is one, and `picker` chooses that.
 */
export function Model({ session, item, file, animation, picker }) {
  const { bytes, triangles, parts } = item;
  const canvas = useRef();
  const scene = useRef();
  const [ready, setReady] = useState(false);
  const [chosen, setMode] = useState("textured");
  const [gain, setGain] = useState(100);
  const [error, setError] = useState(null);
  const has = { textured: parts.some((part) => part.texture), wireframe: triangles <= WIRED };
  const modes = Object.keys(MODES).filter((mode) => has[mode] ?? true);
  const mode = modes.includes(chosen) ? chosen : modes[0];
  useEffect(() => {
    let live = true;
    const fail = (e) => {
      if (!live) return;
      note(e);
      setError(faultOf(e));
    };
    try {
      const drawn = (scene.current = draw(canvas.current, bytes, parts));
      drawn.ready().then(() => live && setReady(true), fail);
      return () => {
        live = false;
        scene.current = null;
        drawn.dispose();
      };
    } catch (e) {
      fail(e);
    }
  }, []);
  useEffect(() => scene.current?.show(mode, gain), [mode, gain]);
  if (error) return <Unavailable fault={error} file={file} />;
  return (
    <div className="stage" data-of="model">
      <Facts>
        {t("Triangles")} {count(triangles)} · {t("Vertices")} {count(item.vertices)}
        {item.bones > 0 && (
          <>
            {" "}
            · {t("Bones")} {count(item.bones)}
          </>
        )}
      </Facts>
      <canvas ref={canvas} aria-label={t("Model preview")} />
      {!ready && <PreviewSkeleton />}
      <div className="stageTools">
        {picker}
        {ready && animation && (
          <Player
            key={keyOf(animation.path, animation.archive)}
            session={session}
            model={file}
            animation={animation}
            pose={(matrices) => scene.current?.pose(matrices)}
          />
        )}
        <Capsule
          items={modes.map((id) => ({ id, label: t(MODES[id].label) }))}
          active={mode}
          onSelect={setMode}
          ariaLabel={t("Shading")}
        />
        <ToolBar label={t("Viewport")}>
          <ToolName icon={<IconSun />}>{t("Light")}</ToolName>
          <Slider
            inline
            hideLabel
            label={t("Light")}
            min={20}
            max={175}
            value={gain}
            disabled={!MODES[mode].lit}
            onChange={setGain}
            format={percent}
          />
          <ToolBarGap />
          <BarButton
            label={t("Reset view")}
            onClick={() => {
              scene.current?.reset();
              setGain(100);
            }}
          >
            <IconScan />
          </BarButton>
        </ToolBar>
      </div>
    </div>
  );
}

/** About how wide the list of animations will be, in pixels. */
const PICKER = 220;

/** A model with the animations that fit it, once a person asks for them. */
function Animated({ session, item, file }) {
  const [asked, ask] = useState(false);
  const partners = usePartners(session, asked ? file : null, t("Animation"), t("No animation"));
  const button = (
    <>
      {partners.error && <span className="stageNote">{reason(partners.error)}</span>}
      <Button size="sm" leading={<IconPlay />} onClick={() => (partners.error ? partners.retry() : ask(true))}>
        {t("Find animations")}
      </Button>
    </>
  );
  const none = partners.none && <span className="stageNote">{t("No animations found for this model")}</span>;
  const pending = partners.pending && (
    <span role="status" aria-label={t("Loading")}>
      <Skeleton width={PICKER} height={28} />
    </span>
  );
  const picker = item.bones > 0 && (none || partners.picker || pending || button);
  return <Model session={session} item={item} file={file} animation={partners.chosen} picker={picker} />;
}

export const ModelView = ({ session, file }) => (
  <Loaded session={session} file={file} load={readModel}>
    {(item, file) => <Animated key={keyOf(file.path, file.archive)} session={session} item={item} file={file} />}
  </Loaded>
);
