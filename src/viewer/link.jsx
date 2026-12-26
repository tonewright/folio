// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { shortName } from "../paths";

/** A package that a file refers to, which opens if it is mounted. `link` is `{ name, path }`. */
export function PackageLink({ link, act, children = shortName(link.name) }) {
  if (!link.path) return <span title={link.name}>{children}</span>;
  return (
    <button
      type="button"
      className="link"
      title={link.path}
      onClick={(e) => {
        e.stopPropagation();
        act.open({ path: link.path, archive: null });
      }}
    >
      {children}
    </button>
  );
}
