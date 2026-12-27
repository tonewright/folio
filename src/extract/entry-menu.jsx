// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { IconExtract, IconQueue } from "../icons";
import { Menu } from "../parts/menu";
import { useAmounts } from "./amounts";
import { describe } from "./describe";

/** What a right click on files, a folder or an archive offers. `menu` is `{ x, y, entries, after }`, with `after` as `useExtraction` has it. */
export function EntryMenu({ menu, session, extraction, close }) {
  const { x, y, entries, after } = menu;
  const { total } = useAmounts(session.id, entries);
  const name = entries.length > 1 ? t("# selected", entries.length) : describe(entries[0], session).name;
  function queue() {
    extraction.add(entries);
    after?.();
  }
  return (
    <Menu
      x={x}
      y={y}
      label={name}
      title={entries.length === 1 && total?.files > 1 ? name + " · " + t("# files", total.files) : name}
      items={[
        { Icon: IconExtract, label: t("Extract"), run: () => extraction.ask(entries, after) },
        { Icon: IconQueue, label: t("Add to queue"), run: queue },
      ]}
      close={close}
    />
  );
}
