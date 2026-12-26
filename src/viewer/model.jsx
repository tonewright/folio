// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef, useState } from "react";
import { BarButton, Capsule, Slider, ToolBar, ToolBarGap, ToolName } from "@lumen/core";
import { controls, orbit, plain, shading, STUDIO, Viewer } from "@tonewright/scena";
import { load, read } from "@tonewright/scena/wire";
import { t } from "../i18n";
import { IconScan, IconSun } from "../icons";
import { Notice } from "../parts/notice";
import { PreviewSkeleton } from "./skeleton";

// Fills more of the view than Scena's own framing.
const CLOSER = 1.26;
const normals = shading({
  name: "directions",
  shade: "vec3 shade(Surface s, Light l) { return pow(0.5 + 0.5 * s.normal, vec3(2.2)); }",
});

/** A mesh to turn, from the Scena payload in its packet. */
export function Model({ bytes }) {
  const canvas = useRef();
  const scene = useRef();
  const [ready, setReady] = useState(false);
  const [mode, setMode] = useState("Clay");
  const [gain, setGain] = useState(100);
  const [error, setError] = useState("");
  useEffect(() => {
    let viewer;
    let camera;
    let live = true;
    try {
      const element = canvas.current;
      viewer = new Viewer(element, { shadings: [plain, normals], scale: 1.35 });
      load(viewer, read(bytes.slice().buffer));
      const box = viewer.box("asset");
      camera = controls(element, box, () => viewer.changed());
      camera.orbit = orbit.zoom(camera.orbit, CLOSER);
      scene.current = {
        update(mode, gain) {
          const material =
            mode === "Clay"
              ? plain.material({ colour: [0.58, 0.65, 0.72].map((v) => (v * gain) / 100), values: { gloss: 0.29 } })
              : normals.material();
          viewer.frames(({ aspect }) => ({
            draws: [{ mesh: "asset", material }],
            camera: camera.camera(aspect),
            light: STUDIO,
            finish: { tone: mode === "Clay" },
          }));
        },
        reset() {
          const size = { width: element.clientWidth, height: element.clientHeight };
          camera.orbit = orbit.zoom(orbit.frame(box, size), CLOSER);
          viewer.changed();
        },
      };
      viewer
        .ready()
        .then(() => {
          if (live) setReady(true);
        })
        .catch((e) => {
          if (live) setError(String(e));
        });
    } catch (e) {
      setError(String(e));
    }
    return () => {
      live = false;
      scene.current = null;
      camera?.dispose();
      viewer?.dispose();
    };
  }, [bytes]);
  useEffect(() => scene.current?.update(mode, gain), [mode, gain, bytes]);
  if (error) return <Notice title={t("Preview unavailable")} hint={error} />;
  return (
    <div className="visual">
      <canvas ref={canvas} aria-label={t("Model preview")} />
      {!ready && <PreviewSkeleton />}
      <div className="mode">
        <Capsule
          items={["Clay", "Normals"].map((id) => ({ id, label: t(id) }))}
          active={mode}
          onSelect={setMode}
          ariaLabel={t("Shading")}
        />
      </div>
      <div className="tools">
        <ToolBar label={t("Viewport")}>
          <ToolName icon={<IconSun />}>{t("Studio")}</ToolName>
          <Slider
            inline
            hideLabel
            label={t("Lighting")}
            min={20}
            max={175}
            value={gain}
            disabled={mode === "Normals"}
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
