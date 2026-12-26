// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef, useState } from "react";
import { BarButton, Capsule, Slider, ToolBar, ToolBarGap, ToolName } from "@lumen/core";
import { controls, orbit, plain, shading, STUDIO, Viewer } from "@tonewright/scena";
import { load, read } from "@tonewright/scena/wire";
import { readModel } from "../../backend/backend";
import { count, t } from "../../i18n";
import { IconScan, IconSun } from "../../icons";
import { Notice } from "../../parts/notice";
import { Facts, Loaded } from "../loaded";
import { PreviewSkeleton } from "../skeleton";
import { cornersOf } from "./wire";
import "./stage.css";

// Fills more of the view than Scena's own framing.
const CLOSER = 1.26;
// A wireframe needs three vertices of its own for each triangle. A mesh with more has none.
const WIRED = 1_000_000;

const normals = shading({
  name: "directions",
  shade: "vec3 shade(Surface s, Light l) { return pow(0.5 + 0.5 * s.normal, vec3(2.2)); }",
});
const wires = shading({
  name: "wires",
  shade: `
vec3 shade(Surface s, Light l) {
  vec3 away = s.vertex_colour.rgb / max(fwidth(s.vertex_colour.rgb), vec3(1e-6));
  float line = 1.0 - smoothstep(0.4, 1.4, min(min(away.r, away.g), away.b));
  vec3 lit = s.colour * (0.35 + 0.65 * max(dot(s.normal, l.key), 0.0));
  return mix(lit, vec3(0.62, 0.72, 0.8), line);
}`,
});
const CLAY = [0.58, 0.65, 0.72];

const clay = (gain) => plain.material({ colour: CLAY.map((v) => (v * gain) / 100), values: { gloss: 0.29 } });

/** The draw of a part with its colour texture, or without if it has none that this GPU can read. */
function textured({ first, count, texture, coverage }, gain, readable) {
  const colour = [gain / 100, gain / 100, gain / 100];
  const material = readable(texture)
    ? plain.material({ base: texture, colour, coverage, cutoff: 1 / 3, values: { gloss: 0.12 } })
    : clay(gain);
  return { mesh: "asset", first, count, material };
}

/** What each mode draws of a mesh, and whether the lighting changes it. */
const MODES = {
  textured: {
    label: "Textured",
    lit: true,
    // What can be seen through comes last, over what is behind it.
    draws: (gain, parts, readable) =>
      [false, true].flatMap((last) =>
        parts.filter((part) => (part.coverage === "blend") === last).map((part) => textured(part, gain, readable)),
      ),
  },
  shaded: { label: "Shaded", lit: true, draws: (gain) => [{ mesh: "asset", material: clay(gain) }] },
  wireframe: { label: "Wireframe", draws: () => [{ mesh: "wires", material: wires.material({ colour: [0.06, 0.075, 0.09] }) }] },
  normals: { label: "Normals", draws: () => [{ mesh: "asset", material: normals.material() }] },
};

/** Draws the `parts` of the Scena payload `bytes` in `canvas`. Returns what sets how, and what stops it. */
function draw(canvas, bytes, parts) {
  const viewer = new Viewer(canvas, { shadings: [plain, normals, wires], scale: 1.35 });
  const payload = read(bytes.slice().buffer);
  const readable = (name) => viewer.formats.includes(payload.textures.get(name)?.format);
  load(viewer, { ...payload, textures: new Map([...payload.textures].filter(([name]) => readable(name))) });
  const box = viewer.box("asset");
  const camera = controls(canvas, box, () => viewer.changed());
  const frame = () => orbit.zoom(orbit.frame(box, { width: canvas.clientWidth, height: canvas.clientHeight }), CLOSER);
  camera.orbit = orbit.zoom(camera.orbit, CLOSER);
  let wired = false;
  return {
    ready: () => viewer.ready(),
    show(mode, gain) {
      if (mode === "wireframe" && !wired) viewer.mesh("wires", cornersOf(payload.meshes.get("asset")));
      wired ||= mode === "wireframe";
      const { lit } = MODES[mode];
      const draws = MODES[mode].draws(gain, parts, readable);
      viewer.frames(({ aspect }) => ({ draws, camera: camera.camera(aspect), light: STUDIO, finish: { tone: !!lit } }));
    },
    reset() {
      camera.orbit = frame();
      viewer.changed();
    },
    dispose() {
      camera.dispose();
      viewer.dispose();
    },
  };
}

/** A mesh to turn. */
function Model({ item }) {
  const { bytes, triangles, parts } = item;
  const canvas = useRef();
  const scene = useRef();
  const [ready, setReady] = useState(false);
  const [chosen, setMode] = useState("textured");
  const [gain, setGain] = useState(100);
  const [error, setError] = useState("");
  const has = { textured: parts.some((part) => part.texture), wireframe: triangles <= WIRED };
  const modes = Object.keys(MODES).filter((mode) => has[mode] ?? true);
  const mode = modes.includes(chosen) ? chosen : modes[0];
  useEffect(() => {
    let live = true;
    const fail = (e) => live && setError(String(e));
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
  if (error) return <Notice title={t("Preview unavailable")} hint={error} />;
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
        <Capsule
          items={modes.map((id) => ({ id, label: t(MODES[id].label) }))}
          active={mode}
          onSelect={setMode}
          ariaLabel={t("Shading")}
        />
        <ToolBar label={t("Viewport")}>
          <ToolName icon={<IconSun />}>{t("Studio")}</ToolName>
          <Slider
            inline
            hideLabel
            label={t("Lighting")}
            min={20}
            max={175}
            value={gain}
            disabled={!MODES[mode].lit}
            onChange={setGain}
            format={(n) => n + "%"}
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

export const ModelView = ({ session, file }) => (
  <Loaded session={session} file={file} load={async (file) => ({ ...(await readModel(file)), file })}>
    {(item) => <Model key={item.file.path + item.file.archive} item={item} />}
  </Loaded>
);
