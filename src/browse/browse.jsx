// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Button } from "@lumen/core";
import { keyOf, useAnswer, useDelayed } from "../backend/answer";
import { countKinds } from "../backend/backend";
import { count, diagnostic, t } from "../i18n";
import { Notice } from "../parts/notice";
import { PATIENCE } from "../viewer/loaded";
import { Viewer } from "../viewer/viewer";
import { FileList } from "./file-list";
import { Folders } from "./folders";
import { KINDS } from "./kinds";
import "./browse.css";


/** The kinds that the files of a folder have, to narrow the list by. */
function Kinds({ session, place, act }) {
  const { archive, folder } = place;
  const query = { archive, folder, text: "", kind: null };
  const searched = place.text.trim() !== "";
  const { value, pending } = useAnswer(session.id, searched ? null : keyOf(archive, folder), () => countKinds(query));
  const slow = useDelayed(pending, PATIENCE);
  const kinds = searched || !value || slow ? [] : Object.keys(KINDS).filter((kind) => value[kind]);
  if (kinds.length < 2) return null;
  return kinds.map((kind) => (
    <button
      key={kind}
      type="button"
      className="lm-chip kind"
      aria-pressed={place.kind === kind}
      onClick={() => act.narrow(kind)}
    >
      {t(KINDS[kind].many)}
      <small>{count(value[kind])}</small>
    </button>
  ));
}

function NoFiles({ place, error, act }) {
  if (error) return <Notice title={t("Could not list the files")} hint={diagnostic(error)} />;
  if (!place.text.trim() && !place.kind)
    return <Notice title={t("No files available")} hint={t("The archives may be locked or empty.")} />;
  return (
    <Notice title={t("No matches")} hint={t("Try other words.")}>
      <Button onClick={() => act.find("")}>{t("Clear")}</Button>
    </Notice>
  );
}

/** The folders, the files of one of them, and the file that is open. */
export function Browse({ session, view, act, files, at, scroller }) {
  const { place } = view;
  const { file } = place;
  // The list held now may still be of the last place.
  const listed = files.key && JSON.parse(files.key);
  const slow = useDelayed(files.pending, PATIENCE);
  return (
    <div className="browse" data-file={file ? "" : undefined}>
      <Folders session={session} view={view} act={act} />
      <section className="list" aria-label={t("Files")} aria-busy={files.pending}>
        <div className="listHead">
          <Kinds session={session} place={place} act={act} />
          <span className="space" />
          {files.ready && !files.error && <small>{count(files.count)}</small>}
        </div>
        {files.count > 0 && !files.error && !(slow && files.pending) ? (
          <FileList
            key={files.key}
            session={session.id}
            count={files.count}
            fileAt={(i) => {
              const path = files.item(i);
              return path && { path, archive: listed.archive };
            }}
            see={files.see}
            folder={listed.folder}
            open={file}
            at={at}
            grid={view.grid && !file}
            pick={act.pick}
            scroller={scroller}
          />
        ) : (
          files.ready && <NoFiles place={place} error={files.error} act={act} />
        )}
      </section>
      {file && <Viewer session={session} file={file} view={view.view} act={act} />}
    </div>
  );
}
