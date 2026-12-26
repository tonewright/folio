// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { Capsule } from "@lumen/core";
import { readPicture } from "../../backend/backend";
import { count, t } from "../../i18n";
import { Picture } from "../../parts/picture";
import { Facts, Loaded } from "../loaded";
import "./stage.css";

const CHANNELS = ["RGB", "R", "G", "B", "A"].map((id) => ({ id, label: id }));

// A picture smaller than this keeps its pixels sharp.
export const SMALL = 512;

/** A texture: its colours, or one of its channels. */
export function PictureView({ session, file }) {
  const [channel, setChannel] = useState("RGB");
  return (
    <Loaded session={session} file={file} load={readPicture}>
      {(item) => (
        <div className="stage" data-of="picture" data-small={item.width < SMALL || undefined}>
          <Facts>
            {item.full.map(count).join(" × ")} · {item.format.replace("PF_", "")}
          </Facts>
          <Picture item={item} channel={channel} />
          <div className="stageTools">
            <Capsule items={CHANNELS} active={channel} onSelect={setChannel} ariaLabel={t("Channel")} />
          </div>
        </div>
      )}
    </Loaded>
  );
}
