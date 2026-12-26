// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { readUses } from "../../backend/backend";
import { Thumbnail, useThumbnails } from "../../browse/thumbnail";
import { count, t } from "../../i18n";
import { Notice } from "../../parts/notice";
import { Virtual } from "../../parts/virtual";
import { shortName } from "../../paths";
import { Loaded } from "../loaded";
import "../../browse/file-list.css";
import "./uses.css";

const ROW = 48;

function Uses({ session, uses, act }) {
  const [[first, last], setRange] = useState([0, 0]);
  const fileOf = ({ path }) => path && { path, archive: null };
  const thumbnail = useThumbnails(session, uses.slice(first, last).map(fileOf).filter(Boolean));
  return (
    <>
      <div className="viewBar">
        <p>
          {t("Packages")} {count(uses.length)}
        </p>
      </div>
      <Virtual count={uses.length} height={ROW} onRange={(first, last) => setRange([first, last])} className="uses">
        {(i) => {
          const use = uses[i];
          const file = fileOf(use);
          return (
            <button
              key={i}
              type="button"
              className="entryRow lm-bed lm-bed--row"
              disabled={!file}
              title={use.name}
              onClick={() => act.open(file)}
            >
              <Thumbnail item={file ? thumbnail(file) : null} />
              <span className="entryName">
                {shortName(use.name)}
                <small>{[use.class, file ? use.name : t("Not in these archives")].filter(Boolean).join(" · ")}</small>
              </span>
            </button>
          );
        }}
      </Virtual>
    </>
  );
}

/** The packages that a package needs. */
export const UsesView = ({ session, file, act }) => (
  <Loaded session={session} file={file} load={readUses}>
    {(uses) =>
      uses.length ? <Uses session={session} uses={uses} act={act} /> : <Notice title={t("Uses no other packages")} />
    }
  </Loaded>
);
