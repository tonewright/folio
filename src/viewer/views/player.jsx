// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useLayoutEffect, useState } from "react";
import { BarButton, Slider, ToolBar } from "@lumen/core";
import { useSupply } from "../../backend/answer";
import { readMotion } from "../../backend/backend";
import { isCalm } from "../../calm";
import { diagnostic, seconds, t } from "../../i18n";
import { IconPause, IconPlay } from "../../icons";
import { hasFailed, lengthOf, PIECE, piecesAt, poseAt } from "../motion";

// The longest step from one picture to the next, so that a window that was away goes on from where it was.
const STEP = 0.1;

/** Plays `animation` over and over on `model`, and hands each pose to `pose`. */
export function Player({ session, model, animation, pose }) {
  const supply = useSupply(session, { keep: 48 });
  const [playing, setPlaying] = useState(() => !isCalm());
  const [at, setAt] = useState(0);
  const motion = supply.get(0);
  const length = motion ? lengthOf(motion) : 0;
  const matrices = motion ? poseAt(motion, at, (piece) => supply.get(piece)?.matrices) : null;
  const waits = !matrices;
  const failed = hasFailed(motion, at, (piece) => supply.get(piece));

  useEffect(() => {
    const load = async ([piece]) => [await readMotion(model, animation, piece * PIECE, PIECE)];
    supply.want(piecesAt(motion, at), load);
  });
  useLayoutEffect(() => {
    if (matrices) pose(matrices);
  }, [at, waits]);
  useLayoutEffect(() => () => pose(null), []);
  useEffect(() => {
    if (!playing || waits || !(length > 0)) return;
    let last = performance.now();
    let asked = requestAnimationFrame(function step(now) {
      const passed = Math.min((now - last) / 1000, STEP);
      last = now;
      setAt((at) => (at + Math.max(passed, 0)) % length);
      asked = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(asked);
  }, [playing, waits, length]);

  if (failed) return <span className="stageNote">{diagnostic(supply.error)}</span>;
  return (
    <ToolBar label={t("Animation")}>
      <BarButton label={playing ? t("Pause") : t("Play")} disabled={!(length > 0)} onClick={() => setPlaying(!playing)}>
        {playing ? <IconPause /> : <IconPlay />}
      </BarButton>
      <Slider
        inline
        hideLabel
        label={t("Time")}
        width={200}
        min={0}
        max={length || 1}
        step={0.01}
        value={at}
        disabled={!(length > 0)}
        onChange={(at) => {
          setPlaying(false);
          setAt(at);
        }}
        format={() => `${seconds(at)} / ${seconds(length)}`}
      />
    </ToolBar>
  );
}
