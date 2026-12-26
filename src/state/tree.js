// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The rows of a tree whose branches are loaded as they open.

/**
 * Returns the rows that show, as `{ key, node, level, open }`. `inside(node)` returns what a node holds as
 * `{ items, count }`, or undefined while it loads. Where not all has loaded, a row `{ key, waiting: node, level }` stands for
 * the rest.
 */
export function rowsOf(nodes, isOpen, inside, level = 0, rows = []) {
  for (const node of nodes) {
    const open = !!node.nested && isOpen(node);
    rows.push({ key: node.key, node, level, open });
    if (!open) continue;
    const held = inside(node);
    if (held) rowsOf(held.items, isOpen, inside, level + 1, rows);
    if (!held || held.items.length < held.count) rows.push({ key: node.key + " …", waiting: node, level: level + 1 });
  }
  return rows;
}

/**
 * Returns what an arrow key does at row `at`: `{ to }` moves to a row and `{ toggle }` opens or closes a node. Null is
 * nothing. A row that waits for others is passed over.
 */
export function treeMove(rows, at, key) {
  const row = rows[at];
  const moveTo = (to) => (to < 0 ? null : { to });
  if (key === "ArrowDown") return moveTo(rows.findIndex((other, i) => i > at && other.node));
  if (key === "ArrowUp") return moveTo(rows.slice(0, at).findLastIndex((other) => other.node));
  if (key === "ArrowRight" && row?.node?.nested) {
    if (!row.open) return { toggle: row.node };
    return rows[at + 1]?.node ? { to: at + 1 } : null;
  }
  if (key === "ArrowLeft" && row) {
    if (row.open) return { toggle: row.node };
    return moveTo(rows.slice(0, at).findLastIndex((other) => other.level < row.level));
  }
  return null;
}
