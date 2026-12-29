// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useMemo } from "react";
import { Button, Capsule } from "@lumen/core";
import { useSupply } from "../backend/answer";
import { findFolders } from "../backend/backend";
import { bytes, count, locale, reason, t } from "../i18n";
import { IconArchive, IconCircleAlert, IconFolder, IconLock } from "../icons";
import { Tree } from "../parts/tree";
import { joined } from "../paths";
import { branchKey, branchOf } from "../state/browser";
import { folderEntry } from "../state/queue";
import { rowsOf } from "../state/tree";
import "./folders.css";

const folderNode = (archive, { path, files, nested }) => ({
  key: branchKey(archive, path),
  name: path.split("/").at(-2),
  end: count(files),
  nested,
  Icon: IconFolder,
});

/** The archives by name, those that did not open last. */
function archiveNodes(archives) {
  const names = new Intl.Collator(locale, { numeric: true, sensitivity: "base" });
  return archives
    .map((row, i) => ({
      key: row.status === "mounted" ? branchKey(row.archive, "") : "closed " + i,
      name: row.name,
      title: [joined(row.folder, row.name), reason(row.error)].filter(Boolean).join("\n"),
      end: row.status === "mounted" ? row.bytes !== null && bytes(row.bytes) : row.status === "locked" ? t("Locked") : t("Failed"),
      nested: row.status === "mounted",
      closed: row.status !== "mounted",
      Icon: { mounted: IconArchive, locked: IconLock, failed: IconCircleAlert }[row.status],
    }))
    .sort((a, b) => Number(a.closed) - Number(b.closed) || names.compare(a.name, b.name));
}

/** The folders of the game, or its archives with the folders of each. `menu` is as `FileList` has it, for entries. */
export function Folders({ session, view, act, menu }) {
  const { report } = session;
  const { place, archives, open } = view;
  const supply = useSupply(session.id, { keep: 5000 });
  const inside = (node) => {
    const held = supply.get(node.key);
    return held === undefined ? undefined : { items: held ?? [], count: held?.length ?? 0 };
  };
  const roots = useMemo(() => archiveNodes(report.archives), [report, locale]);
  const game = { key: branchKey(null, ""), nested: true };
  const rows = archives
    ? rowsOf(roots, (node) => open.has(node.key), inside)
    : rowsOf([game], (node) => node === game || open.has(node.key), inside, -1).slice(1);
  const missing = rows.filter((row) => row.waiting).map((row) => row.waiting.key);
  useEffect(() => {
    supply.want(missing, async ([key]) => {
      const { archive, folder } = branchOf(key);
      return [(await findFolders(archive, folder)).map((held) => folderNode(archive, held))];
    });
  }, [session.id, missing.join()]);

  // A search looks through every folder.
  const selected = place.text.trim() ? null : branchKey(place.archive, place.folder);
  function select(node) {
    if (node.closed) return;
    const { archive, folder } = branchOf(node.key);
    // A second click on a folder closes its branch.
    if (node.key === selected && !place.file) act.toggle(node.key);
    else act.enter(archive, folder);
  }
  return (
    <aside className="folders">
      <Capsule
        inset
        items={[
          { id: "folders", label: t("Folders") },
          { id: "archives", label: t("Archives") },
        ]}
        active={archives ? "archives" : "folders"}
        onSelect={(id) => act.showArchives(id === "archives")}
        ariaLabel={t("Browse by")}
      />
      <Tree
        key={archives}
        rows={rows}
        label={archives ? t("Archives") : t("Folders")}
        selected={selected}
        toggle={(node) => act.toggle(node.key)}
        select={select}
        menu={(e, node) => {
          if (node.closed) return;
          const { archive, folder } = branchOf(node.key);
          menu(e, [folderEntry(archive, folder)]);
        }}
      >
        {({ name, title, end, closed, Icon }) => (
          <>
            <Icon size={15} />
            <span className="branchName" title={title ?? name} data-closed={closed || undefined}>
              {name}
            </span>
            <small>{end}</small>
          </>
        )}
      </Tree>
      {report.locked > 0 && (
        <div className="lockedNote">
          <span>
            {session.active.keyfile
              ? t("# archives are locked. Your key file has no key for them.", report.locked)
              : t("# archives are locked. They need a key file.", report.locked)}
          </span>
          <Button size="sm" onClick={() => act.showSettings()}>
            {session.active.keyfile ? t("Change key file") : t("Choose key file")}
          </Button>
        </div>
      )}
      {archives && (
        <Button size="sm" onClick={session.close}>
          {t("Close archives")}
        </Button>
      )}
    </aside>
  );
}
