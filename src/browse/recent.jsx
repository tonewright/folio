// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { Notice } from "../parts/notice";
import { FileList } from "./file-list";

/** The files opened since the game was, latest first. */
export function Recent({ session, view, act, scroller }) {
  const { recents, grid } = view;
  if (!recents.length) return <Notice title={t("No recent files")} hint={t("Files you open will show here.")} />;
  return (
    <FileList
      session={session.id}
      count={recents.length}
      fileAt={(i) => recents[i]}
      grid={grid}
      pick={act.open}
      scroller={scroller}
    />
  );
}
