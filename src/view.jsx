import { t, count } from "./i18n";
import { useEffect, useRef, useState } from "react";
import { Viewer, STUDIO, plain, controls, orbit, shading } from "@tonewright/scena";
import { load, read } from "@tonewright/scena/wire";
import { Skeleton, LineTabs, BarButton, Capsule, ToolBar, ToolName, ToolBarGap, Slider, glyph } from "@lumen/core";
import { Scan, Sun, ArrowUpRight } from "lucide-react";
const [Fit, Light, Open] = [Scan, Sun, ArrowUpRight].map(glyph);
const normals = shading({
  name: "directions",
  shade: "vec3 shade(Surface s, Light l){return pow(.5+.5*s.normal,vec3(2.2));}",
});
const options = (values) => values.map((id) => ({ id, label: id }));
const channels = options(["RGB", "R", "G", "B", "A"]);
function Model({ bytes }) {
  const ref = useRef(),
    draw = useRef();
  const [ready, done] = useState(false);
  const [mode, setMode] = useState("Clay"),
    [gain, light] = useState(100),
    [error, fail] = useState("");
  useEffect(() => {
    let viewer,
      cam,
      alive = true;
    try {
      const c = ref.current;
      viewer = new Viewer(c, { shadings: [plain, normals], scale: 1.35 });
      const data = read(bytes);
      load(viewer, data);
      const box = viewer.box("asset");
      cam = controls(c, box, () => viewer.changed());
      cam.orbit = orbit.zoom(cam.orbit, 1.26);
      draw.current = {
        update(mode, gain) {
          const material =
            mode === "Clay"
              ? plain.material({ colour: [0.58, 0.65, 0.72].map((v) => (v * gain) / 100), values: { gloss: 0.29 } })
              : normals.material();
          viewer.frames(({ aspect }) => ({
            draws: [{ mesh: "asset", material }],
            camera: cam.camera(aspect),
            light: STUDIO,
            finish: { tone: mode === "Clay" },
          }));
        },
        reset() {
          cam.orbit = orbit.zoom(orbit.frame(box, { width: c.clientWidth, height: c.clientHeight }), 1.26);
          viewer.changed();
        },
      };
      viewer
        .ready()
        .then(() => {
          if (alive) done(true);
        })
        .catch((e) => {
          if (alive) fail(String(e));
        });
    } catch (e) {
      fail(String(e));
    }
    return () => {
      alive = false;
      draw.current = null;
      cam?.dispose();
      viewer?.dispose();
    };
  }, [bytes]);
  useEffect(() => draw.current?.update(mode, gain), [mode, gain, bytes]);
  if (error) return <div className="notice">{error}</div>;
  return (
    <div className="visual">
      <canvas ref={ref} aria-label={t("Model preview")} />
      {!ready && (
        <div className="loadingPreview" role="status" aria-label={t("Loading")}>
          <Skeleton width="55%" height="auto" />
        </div>
      )}
      <div className="mode">
        <Capsule
          items={options(["Clay", "Normals"]).map((o) => ({ ...o, label: t(o.id) }))}
          active={mode}
          onSelect={setMode}
          ariaLabel={t("Shading")}
        />
      </div>
      <div className="tools">
        <ToolBar label={t("Viewport")}>
          <ToolName icon={<Light />}>{t("Studio")}</ToolName>
          <Slider
            inline
            hideLabel
            label={t("Lighting")}
            min={20}
            max={175}
            value={gain}
            disabled={mode === "Normals"}
            onChange={light}
            format={(n) => n + "%"}
          />
          <ToolBarGap />
          <BarButton
            label={t("Reset view")}
            onClick={() => {
              draw.current?.reset();
              light(100);
            }}
          >
            <Fit />
          </BarButton>
        </ToolBar>
      </div>
    </div>
  );
}
function Texture({ data }) {
  const [mode, setMode] = useState("RGB"),
    ref = useRef();
  useEffect(() => {
    const { width: w, height: h, bytes } = data;
    const pixels = new Uint8ClampedArray(bytes.slice(0));
    const k = "RGBA".indexOf(mode);
    for (let i = 0; i < pixels.length; i += 4) {
      if (k !== -1) pixels[i] = pixels[i + 1] = pixels[i + 2] = pixels[i + k];
      pixels[i + 3] = 255;
    }
    ref.current.getContext("2d").putImageData(new ImageData(pixels, w, h), 0, 0);
  }, [mode, data]);
  return (
    <div className="visual texture">
      <canvas width={data.width} height={data.height} ref={ref} />
      <div className="mode">
        <Capsule items={channels} active={mode} onSelect={setMode} ariaLabel={t("Channel")} />
      </div>
    </div>
  );
}
function Text({ data }) {
  const file = data.kind === "File";
  const buf = file ? new Uint8Array(data.bytes) : null;
  const text = file ? new TextDecoder().decode(buf) : "";
  return (
    <div className="text">
      <h4>{file ? t("Preview") + " · " + count(buf.length) + " B" : t("Objects")}</h4>
      {file ? (
        <pre>
          {/[\x00-\x08\x0e-\x1f]/.test(text) ? Array.from(buf, (x) => x.toString(16).padStart(2, "0")).join(" ") : text}
        </pre>
      ) : (
        data.objects.map((s, i) => <div key={i}>{s}</div>)
      )}
    </div>
  );
}
export function View({ path, data, go, inspect }) {
  const [tab, change] = useState("about");
  const model = data.kind.endsWith("mesh"),
    tex = data.kind === "Texture";
  const info = data.info || {};
  const links = data.links || [];

  return (
    <div className="subject">
      {(inspect || (!model && !tex)) && (
        <section className="about">
          <LineTabs
            ariaLabel={t("Details")}
            tabs={[
              { id: "about", label: t("Details") },
              { id: "inside", label: t("Objects") },
            ]}
            active={tab}
            onSelect={change}
          />
          <h1>
            {path
              .split("/")
              .pop()
              .replace(/\.uasset$/i, "")}
          </h1>
          <p>{t(data.kind)}</p>
          {tab === "about" ? (
            <>
              <h4>{t("File")}</h4>
              <div className="break">{path}</div>
              {data.size !== undefined && (
                <div className="pair">
                  <span>{t("Size")}</span>
                  {count(data.size)} B
                </div>
              )}
              {Object.entries(info).map(([k, v]) => (
                <div key={k} className="pair">
                  <span>{t(k)}</span>
                  {typeof v === "boolean" ? t(v ? "Yes" : "No") : typeof v === "number" ? count(v) : String(v)}
                </div>
              ))}
            </>
          ) : (
            <>
              <h4>{t("Objects")}</h4>
              {data.objects?.length ? (
                data.objects.map((o, i) => (
                  <div className="break" key={i}>
                    {o}
                  </div>
                ))
              ) : (
                <p>{t("No exported objects.")}</p>
              )}
            </>
          )}
          {links.length > 0 && <h4>{t("References")}</h4>}
          {links.map((link, i) => (
            <button
              className="asset lm-bed lm-bed--row"
              key={i}
              title={link.name}
              disabled={!link.path}
              onClick={() => go(link.path)}
            >
              <span>
                {link.label === "Parent" ? t(link.label) : link.label}
                <small>{link.name}</small>
              </span>
              {link.path && <Open />}
            </button>
          ))}
        </section>
      )}
      <div className="center">
        {model ? <Model bytes={data.bytes} /> : tex ? <Texture data={data} /> : <Text data={data} />}
        {!inspect && (model || tex) && (
          <div className="caption">
            <div>
              <h2>{path.split("/").pop()}</h2>
              <p>
                {t(data.kind)} · {tex ? info.Dimensions + " · " + info.Format : t("Triangles") + " " + count(info.Triangles)}
              </p>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
