// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { Skeleton } from "@lumen/core";
import { keyOf, useDelayed, usePages, useSupply } from "../../backend/answer";
import { readNodes } from "../../backend/backend";
import { count, diagnostic, t } from "../../i18n";
import { FindField } from "../../parts/find-field";
import { Notice } from "../../parts/notice";
import { Tree } from "../../parts/tree";
import { Virtual } from "../../parts/virtual";
import { rowsOf } from "../../state/tree";
import { PATIENCE } from "../loaded";
import { PreviewSkeleton } from "../skeleton";
import { Value } from "./value";
import "./properties.css";

const PAGE = 200;
const TYPING_DELAY = 120;
// A package with more objects than this shows them closed.
const FEW = 8;

const withKeys = ({ count, items }) => ({ count, items: items.map((node) => ({ ...node, key: String(node.id) })) });

/** The objects of a package, each a tree of its properties. */
function Properties({ session, file, act }) {
  const supply = useSupply(session, { keep: 4000 });
  const [toggled, setToggled] = useState(new Set());
  const [range, setRange] = useState([0, 0]);
  const pageKey = (parent, page) => keyOf(parent, page);
  /** Returns what has loaded of a node, whose pages follow each other. */
  function inside(node) {
    const id = node?.id ?? null;
    const first = supply.get(pageKey(id, 0));
    if (first === undefined) return undefined;
    if (first === null) return { items: [], count: 0 };
    const items = [...first.items];
    for (let page = 1; items.length < first.count; page++) {
      const more = supply.get(pageKey(id, page));
      if (more === null) return { items, count: items.length };
      if (!more) break;
      items.push(...more.items);
    }
    return { items, count: first.count };
  }
  const root = inside(null);
  const few = root && root.count <= FEW;
  const isOpen = (node) => toggled.has(node.key) !== (node.sort === "object" && few);
  const rows = rowsOf(
    [{ key: "all", nested: true }],
    (node) => node.key === "all" || isOpen(node),
    (node) => (node.key === "all" ? root : inside(node)),
    -1,
  ).slice(1);
  const wanted = rows
    .slice(range[0], Math.max(range[1], 1))
    .filter((row) => row.waiting)
    .map(({ waiting }) => {
      const node = waiting.key === "all" ? null : waiting;
      return pageKey(node?.id ?? null, Math.floor((inside(node)?.items.length ?? 0) / PAGE));
    });
  useEffect(() => {
    supply.want(wanted, async ([key]) => {
      const [parent, page] = JSON.parse(key);
      return [withKeys(await readNodes(file, { parent }, page * PAGE, PAGE))];
    });
  }, [wanted.join()]);

  function toggle(node) {
    const next = new Set(toggled);
    if (!next.delete(node.key)) next.add(node.key);
    setToggled(next);
  }
  if (supply.error && !root?.items.length)
    return <Notice title={t("Preview unavailable")} hint={diagnostic(supply.error)} />;
  return (
    <>
      {supply.error && <p className="problem">{diagnostic(supply.error)}</p>}
      <Tree
        rows={rows}
        label={t("Properties")}
        toggle={toggle}
        select={(node) => node.nested && toggle(node)}
        onRange={(first, last) => setRange([first, last])}
      >
        {(node) => (
          <>
            <span className="property" data-sort={node.sort}>
              {node.name}
            </span>
            <Value node={node} act={act} />
          </>
        )}
      </Tree>
    </>
  );
}

/** The properties that hold `text`, each with what it lies in. */
function Found({ found, act }) {
  if (found.error) return <Notice title={t("Preview unavailable")} hint={diagnostic(found.error)} />;
  if (found.ready && !found.count) return <Notice title={t("No matches")} hint={t("Try other words.")} />;
  return (
    <Virtual key={found.key} count={found.count} height={42} onRange={found.see}>
      {(i) => {
        const node = found.item(i);
        return (
          <div className="foundProperty" key={i}>
            {node ? (
              <>
                <small>{node.trail.join(" › ")}</small>
                <div>
                  <span className="property">{node.name}</span>
                  <Value node={node} act={act} />
                </div>
              </>
            ) : (
              <Skeleton width="40%" />
            )}
          </div>
        );
      }}
    </Virtual>
  );
}

export function PropertiesView({ session, file, act }) {
  const [text, setText] = useState("");
  const words = text.trim();
  // Also asked for without words, so that a package that cannot be read says why.
  const load = (offset, limit) => readNodes(file, { text: words }, offset, limit);
  const found = usePages(session, keyOf(file.path, file.archive, words), load, words ? TYPING_DELAY : 0);
  const slow = useDelayed(found.pending, PATIENCE);
  if (!words && found.ready && found.error)
    return <Notice title={t("Preview unavailable")} hint={diagnostic(found.error)} />;
  function content() {
    if (!found.key || slow) return <PreviewSkeleton />;
    // What is held may still be of the last file or of the last words.
    const [path, archive, words] = JSON.parse(found.key);
    if (words) return <Found found={found} act={act} />;
    return <Properties key={keyOf(path, archive)} session={session} file={{ path, archive }} act={act} />;
  }
  return (
    <>
      <div className="viewBar">
        <FindField label={t("Find properties")} value={text} onChange={setText} />
        <span className="space" />
        {words && found.ready && !found.error && <p>{count(found.count)}</p>}
      </div>
      {content()}
    </>
  );
}
