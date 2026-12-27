// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { KINDS } from "../files/kinds";
import { gameName, t } from "../i18n";
import { IconArchive, IconFolder, IconGamepad, IconSearch } from "../icons";
import { assetName, folderName } from "../paths";

/**
 * Says what an entry of the queue is: its name, where it lies, and its icon unless it is a file, which has a thumbnail.
 */
export function describe({ pick }, { report, active }) {
  const { archive, folder, text, kind } = pick.file ? { archive: pick.file.archive } : pick.files.query;
  const held = archive === null ? "" : report.archives.find((row) => row.archive === archive)?.name;
  const within = (path) => [held, path.slice(0, -1)].filter(Boolean).join(" / ");
  if (pick.file) return { name: assetName(pick.file.path), at: within(folderName(pick.file.path)) };
  const of = (name) => (kind ? name + " · " + t(KINDS[kind].many) : name);
  if (text) return { name: of("“" + text + "”"), at: held || t("All files"), Icon: IconSearch };
  if (folder) return { name: of(folder.split("/").at(-2)), at: within(folderName(folder.slice(0, -1))), Icon: IconFolder };
  if (held) return { name: of(held), at: t("Archive"), Icon: IconArchive };
  return { name: of(gameName(active)), at: t("All files"), Icon: IconGamepad };
}
