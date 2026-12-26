// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useMemo, useState } from "react";
import { Button, Capsule } from "@lumen/core";
import { count, diagnostic, locale, t } from "../i18n";
import { IconArchive, IconCircleAlert, IconCircleCheck, IconFolder, IconLock } from "../icons";
import { matches } from "../paths";
import "./archives.css";

const states = {
  mounted: ["Mounted", IconCircleCheck],
  locked: ["Locked", IconLock],
  failed: ["Failed", IconCircleAlert],
};
const UNITS = ["B", "KiB", "MiB", "GiB", "TiB"];

function size(bytes) {
  if (bytes == null) return "—";
  const unit = Math.min(UNITS.length - 1, Math.floor(Math.log2(bytes || 1) / 10));
  return (bytes / 1024 ** unit).toLocaleString(locale, { maximumFractionDigits: 1 }) + " " + UNITS[unit];
}

/** Every archive of the open game with its status, those that did not open first. */
export function Archives({ report, query, showSettings, showLibrary, close }) {
  const [filter, setFilter] = useState("all");
  const rows = useMemo(() => {
    const names = new Intl.Collator(locale, { numeric: true, sensitivity: "base" });
    return [...report.archives].sort(
      (a, b) => Number(b.status === "mounted") - Number(a.status === "mounted") || names.compare(a.name, b.name),
    );
  }, [report, locale]);
  const sharedFolder = rows.every((row) => row.folder === rows[0].folder) ? rows[0]?.folder : null;
  const largest = rows.reduce((max, row) => Math.max(max, row.bytes ?? 0), 0);
  const items = [{ id: "all", label: t("All") + " " + count(rows.length) }];
  for (const [id, [label]] of Object.entries(states)) {
    const n = rows.filter((row) => row.status === id).length;
    if (n) items.push({ id, label: t(label) + " " + count(n) });
  }
  const visible = rows.filter(
    (row) =>
      (filter === "all" || filter === row.status) &&
      (!query || matches([row.name, row.folder, row.status, t(states[row.status][0]), row.error].join(" "), query)),
  );
  return (
    <section className="archives">
      <div className="archiveSummary">
        <div>
          <div className="totals">
            <span>
              {t("Files")} <b>{count(report.files)}</b>
            </span>
            <span>
              {t("Packages")} <b>{count(report.packages)}</b>
            </span>
          </div>
          {report.locked > 0 && <p>{t("Locked archives need a key file.")}</p>}
        </div>
        <div className="archiveActions">
          <Button onClick={close}>{t("Close archives")}</Button>
          <Button variant={report.files ? "plain" : "accent"} onClick={showSettings}>
            {t("Game settings")}
          </Button>
          {report.files > 0 && (
            <Button variant="accent" onClick={showLibrary}>
              {t("Open library")}
            </Button>
          )}
        </div>
      </div>
      <div className="archiveFilters">
        {items.length > 2 ? (
          <Capsule items={items} active={filter} onSelect={setFilter} ariaLabel={t("Status")} />
        ) : (
          <span>{items[1]?.label}</span>
        )}
        {sharedFolder && (
          <span className="folderPath" title={sharedFolder}>
            <IconFolder size={14} />
            <span>{sharedFolder}</span>
          </span>
        )}
        <span>{t("Type to filter")}</span>
      </div>
      <div className="archiveScroll" key={filter + ":" + query}>
        <table className={sharedFolder ? "oneFolder" : undefined}>
          <thead>
            <tr>
              <th>{t("File")}</th>
              {!sharedFolder && <th className="folderCell">{t("Folder")}</th>}
              <th className="archiveSize">{t("Size")}</th>
              <th>{t("Status")}</th>
            </tr>
          </thead>
          <tbody>
            {visible.map((row, i) => {
              const [label, Icon] = states[row.status];
              return (
                <tr key={i}>
                  <td>
                    <div>
                      <IconArchive />
                      <span title={row.folder + " / " + row.name}>{row.name}</span>
                    </div>
                    {row.error && <small>{diagnostic(row.error)}</small>}
                  </td>
                  {!sharedFolder && (
                    <td className="folderCell" title={row.folder}>
                      <bdi dir="ltr">{row.folder}</bdi>
                    </td>
                  )}
                  <td className="archiveSize">
                    <div>
                      {sharedFolder && largest > 0 && row.bytes != null && (
                        <span className="sizeTrack" aria-hidden="true">
                          <span style={{ width: (row.bytes / largest) * 100 + "%" }} />
                        </span>
                      )}
                      {size(row.bytes)}
                    </div>
                  </td>
                  <td>
                    <div className={row.status}>
                      <Icon size={14} />
                      {t(label)}
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
        {!visible.length && <p>{t("No matches")}</p>}
      </div>
    </section>
  );
}
