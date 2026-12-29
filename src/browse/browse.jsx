// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Button } from "@lumen/core";
import { keyOf, useAnswer, useSlow } from "../backend/answer";
import { countKinds, searchFiles } from "../backend/backend";
import { MarksBar } from "../extract/marks-bar";
import { KINDS } from "../files/kinds";
import { count, t } from "../i18n";
import { Divider } from "../parts/divider";
import { Failure } from "../parts/failure";
import { Notice } from "../parts/notice";
import { PluginPanel } from "../plugins/panel";
import { isMarked, marked } from "../state/marks";
import { fileEntry, listEntry, markedEntries } from "../state/queue";
import { Viewer } from "../viewer/viewer";
import { FileList } from "./file-list";
import { Folders } from "./folders";
import "../files/list.css";
import "./browse.css";

/** The kinds that the files of a folder have, to narrow the list by. */
function Kinds({ session, place, act }) {
  const { archive, folder } = place;
  const query = { archive, folder, text: "", kind: null };
  const searched = place.text.trim() !== "";
  const { value, pending } = useAnswer(session.id, searched ? null : keyOf(archive, folder), () => countKinds(query));
  const slow = useSlow(pending);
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
  if (error) return <Failure title={t("Could not list the files")} fault={error} />;
  if (!place.text.trim() && !place.kind)
    return <Notice title={t("No files available")} hint={t("The archives may be locked or empty.")} />;
  return (
    <Notice title={t("No matches")} hint={t("Try other words.")}>
      <Button onClick={() => act.find("")}>{t("Clear")}</Button>
    </Notice>
  );
}

/** The folders, the files of one of them, the file that is open, and the panel of a `plugin` if one shows. */
export function Browse({ session, view, act, extraction, plugin, menu, files, at, scroller }) {
  const { place, marks } = view;
  const { file } = place;
  // The list held now may still be of the last place.
  const listed = files.key && JSON.parse(files.key);
  const slow = useSlow(files.pending);
  const some = files.ready ? marked(marks, files.count) : 0;
  const marking = {
    any: some > 0,
    has: ({ path }) => isMarked(marks, path),
    toggle: ({ path }, i) => files.ready && act.toggleMark(path, i),
    async to(i) {
      if (!files.ready) return;
      const from = Math.max(0, marks.last < 0 ? at : marks.last);
      const [first, last] = [Math.min(from, i), Math.max(from, i)];
      let paths = Array.from({ length: last - first + 1 }, (_, i) => files.item(first + i));
      if (paths.includes(undefined))
        paths = await searchFiles(listed, first, paths.length).then(
          (found) => found.items,
          () => [],
        );
      act.mark(place, paths);
    },
  };
  const whole = listed && listed.folder && !listed.text && !listed.kind;
  return (
    <div className="browse" data-file={file ? "" : undefined} data-plugin={plugin ? "" : undefined}>
      <Folders session={session} view={view} act={act} menu={menu} />
      <Divider pane="folders" label={t("Folders")} fills={file ? ".viewer" : ".list"} />
      <section className="list" aria-label={t("Files")} aria-busy={files.pending}>
        <div className="listHead">
          <Kinds session={session} place={place} act={act} />
          <span className="space" />
          {files.ready && !files.error && <small>{count(files.count)}</small>}
          {files.ready && files.count > 0 && !file && (
            <Button size="sm" onClick={() => extraction.ask([listEntry(listed)])}>
              {whole ? t("Extract folder") : t("Extract all")}
            </Button>
          )}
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
            menu={(e, file) => {
              if (some && marking.has(file)) menu(e, markedEntries(marks, listed), act.unmark);
              else menu(e, [fileEntry(file)]);
            }}
            queued={extraction.queued}
            marks={marking}
            scroller={scroller}
          />
        ) : (
          files.ready && <NoFiles place={place} error={files.error} act={act} />
        )}
        {some > 0 && (
          <MarksBar session={session} marks={marks} query={listed} count={files.count} act={act} extraction={extraction} />
        )}
      </section>
      {file && (
        <>
          <Divider pane="files" label={t("Files")} fills=".viewer" />
          <Viewer session={session} file={file} view={view.view} act={act} extraction={extraction} />
        </>
      )}
      {plugin && (
        <>
          <Divider pane="plugin" label={t("Plugin")} fills={file ? ".viewer" : ".list"} after />
          <PluginPanel session={session} file={file} plugin={plugin} act={act} />
        </>
      )}
    </div>
  );
}
