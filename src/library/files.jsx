// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect } from "react";
import { BarButton, Button } from "@lumen/core";
import { useDelayed } from "../backend/answer";
import { count, diagnostic, t } from "../i18n";
import { IconChevronLeft, IconChevronRight, IconClose } from "../icons";
import { Notice } from "../parts/notice";
import { filterOf, PAGE } from "../state/browser";
import { Gallery, GalleryLoading } from "./gallery";
import "./files.css";

// How long the last page stays while the next is found. Only a longer wait needs placeholders.
const PATIENCE = 180;

function Scope({ scope, act }) {
  return (
    <div className="scope">
      {t("Results")} <span>{scope}</span>
      <BarButton label={t("Clear search")} onClick={act.clearScope}>
        <IconClose />
      </BarButton>
      {t("Type to filter")}
    </div>
  );
}

function NoFiles({ recent, filtered, report, error, act }) {
  let title = t("No matches");
  let hint = t("Try a different filter.");
  if (recent && !filtered) {
    title = t("No recent assets");
    hint = t("Open a file in the library.");
  } else if (!report.files) {
    if (!filtered) title = t("No files available");
    hint = t("Check the archive status.");
  }
  return (
    <Notice title={title} hint={diagnostic(error) || hint}>
      <Button onClick={() => act.show(recent ? "library" : "report")}>{recent ? t("Library") : t("Archives")}</Button>
    </Notice>
  );
}

function Pager({ page, shown, total, act }) {
  const first = page * PAGE;
  return (
    <div className="pager">
      <BarButton label={t("Previous page")} disabled={!page} onClick={() => act.turn(-1)}>
        <IconChevronLeft />
      </BarButton>
      {count(first + 1)} – {count(first + shown)} / {count(total)}
      <BarButton label={t("Next page")} disabled={first + PAGE >= total} onClick={() => act.turn(1)}>
        <IconChevronRight />
      </BarButton>
    </div>
  );
}

/** The library, or the recent files. `found` is the library's search and `recents` the recent files that match. */
export function Files({ view, act, report, found, recents, scroller }) {
  const recent = view.screen === "recent";
  const paths = recent ? recents : (found.value?.paths ?? []);
  const pending = !recent && found.pending;
  const slow = useDelayed(pending, PATIENCE);
  const loading = pending && (slow || !paths.length);
  useLayoutEffect(() => {
    if (!recent) scroller.current.scrollTop = 0;
  }, [found.value]);
  return (
    <>
      {!recent && view.scope && <Scope scope={view.scope} act={act} />}
      <div className="collection" ref={scroller} aria-busy={pending} inert={pending && !loading}>
        {loading ? (
          <GalleryLoading grid={view.grid} />
        ) : paths.length ? (
          <Gallery paths={paths} grid={!recent && view.grid} open={act.open} />
        ) : (
          <NoFiles
            recent={recent}
            filtered={filterOf(view) !== ""}
            report={report}
            error={recent ? "" : found.error}
            act={act}
          />
        )}
      </div>
      {!recent && found.value?.count > PAGE && !pending && (
        <Pager page={view.page} shown={paths.length} total={found.value.count} act={act} />
      )}
    </>
  );
}
