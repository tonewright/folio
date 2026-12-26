// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { PackageLink } from "../link";
import "./value.css";

/** The value of a property, as a node that `readNodes` or `readRows` returns. */
export function Value({ node, act }) {
  const { value, sort, path } = node;
  if (sort === "link")
    return (
      <span className="value" data-sort={path ? sort : undefined}>
        <PackageLink link={{ name: value, path }} act={act} />
      </span>
    );
  // A colour's value starts with the one to paint, as "#rrggbbaa".
  const [colour, ...stated] = sort === "colour" ? value.split(" ") : [];
  return (
    <span className="value" data-sort={sort} title={value}>
      {colour && <i className="swatch" style={{ background: colour.slice(0, 7) }} />}
      {colour ? stated.join(" ") : value}
    </span>
  );
}
