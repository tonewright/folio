// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { Skeleton } from "@lumen/core";
import { keyOf, useSupply } from "../backend/answer";
import { readThumbnails } from "../backend/backend";
import { Picture } from "../parts/picture";
import { KINDS } from "./kinds";
import "./thumbnail.css";

/**
 * Returns a function that gives the thumbnail of a file: undefined until it arrives, and null if there is none. Only `files`
 * are asked for, in their order.
 */
export function useThumbnails(session, files) {
  const supply = useSupply(session, { batch: 10, keep: 600 });
  const keys = files.map((file) => keyOf(file.path, file.archive));
  useEffect(() => {
    supply.want(keys, (keys) =>
      readThumbnails(keys.map((key) => JSON.parse(key)).map(([path, archive]) => ({ path, archive }))),
    );
  }, [session, keys.join()]);
  return (file) => supply.get(keyOf(file.path, file.archive));
}

/** A small picture of a file, or the icon of its kind. */
export function Thumbnail({ item }) {
  const { Icon } = KINDS[item?.kind] ?? KINDS.other;
  // A picture that is already there does not fade in.
  const [late] = useState(item === undefined);
  return (
    <span className="thumb" data-kind={item?.kind} data-late={late || undefined}>
      {item === undefined ? <Skeleton width="100%" height="100%" /> : item?.width ? <Picture item={item} /> : <Icon />}
    </span>
  );
}
