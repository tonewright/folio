// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Draws a model with Scena.

import { controls, orbit, plain, shading, STUDIO, Viewer } from "@tonewright/scena";
import { load, read } from "@tonewright/scena/wire";
import { cornersOf } from "./wire";

// Fills more of the view than Scena's own framing.
const CLOSER = 1.26;
// A wireframe needs three vertices of its own for each triangle. A mesh with more has none.
export const WIRED = 1_000_000;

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
export const MODES = {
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

/** Draws the `parts` of the Scena payload `bytes` in `canvas`. Returns what sets how, what poses it, and what stops it. */
export function draw(canvas, bytes, parts) {
  const viewer = new Viewer(canvas, { shadings: [plain, normals, wires], scale: 1.35 });
  const payload = read(bytes.slice().buffer);
  const readable = (name) => viewer.formats.includes(payload.textures.get(name)?.format);
  load(viewer, { ...payload, textures: new Map([...payload.textures].filter(([name]) => readable(name))) });
  const box = viewer.box("asset");
  const camera = controls(canvas, box, () => viewer.changed());
  const frame = () => orbit.zoom(orbit.frame(box, { width: canvas.clientWidth, height: canvas.clientHeight }), CLOSER);
  camera.orbit = orbit.zoom(camera.orbit, CLOSER);
  let [wired, posed] = [false, null];
  return {
    ready: () => viewer.ready(),
    show(mode, gain) {
      if (mode === "wireframe" && !wired) viewer.mesh("wires", cornersOf(payload.meshes.get("asset")));
      wired ||= mode === "wireframe";
      const { lit } = MODES[mode];
      const draws = MODES[mode].draws(gain, parts, readable);
      viewer.frames(({ aspect }) => ({
        draws,
        camera: camera.camera(aspect),
        light: STUDIO,
        finish: { tone: !!lit },
        poses: posed ? { [draws[0]?.mesh]: posed } : undefined,
      }));
    },
    /** Moves the bones by `matrices`, a new array each time, or lets them rest without. */
    pose(matrices) {
      posed = matrices;
      viewer.changed();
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
