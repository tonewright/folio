// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { Skeleton } from "@lumen/core";
import { readThumbnails } from "../backend/backend";
import { t } from "../i18n";
import { IconBox, IconFile, IconLayers } from "../icons";
import { FileRow } from "../parts/file-row";
import { Picture } from "../parts/picture";
import { assetName, fileName, folderName, isPackage } from "../paths";
import "./gallery.css";

// Thumbnails read by one call, so that a page fills in steps.
const BATCH = 10;

function Thumbnail({ item }) {
  const Icon = item?.kind.includes("Mesh") ? IconBox : item ? IconLayers : IconFile;
  return <div className="thumb">{item?.width ? <Picture item={item} /> : <Icon size={34} />}</div>;
}

/** Returns the thumbnail of each path, by path, as they arrive: undefined until then, and null if there is none. */
function useThumbnails(paths, wanted) {
  const [items, setItems] = useState({});
  useEffect(() => {
    let live = true;
    setItems({});
    const packages = wanted ? paths.filter(isPackage) : [];
    async function load() {
      for (let i = 0; i < packages.length && live; i += BATCH) {
        const batch = packages.slice(i, i + BATCH);
        // Without its thumbnail a file can still be opened, and that says what is wrong.
        const read = await readThumbnails(batch).catch(() => Object.fromEntries(batch.map((path) => [path, null])));
        if (live) setItems((old) => ({ ...old, ...read }));
      }
    }
    load();
    return () => {
      live = false;
    };
  }, [paths, wanted]);
  return items;
}

/** A page of files, as thumbnails or as a list. */
export function Gallery({ paths, open, grid }) {
  const items = useThumbnails(paths, grid);
  if (!grid)
    return (
      <div className="listing">
        {paths.map((path) => (
          <FileRow
            key={path}
            icon={<IconFile />}
            label={fileName(path)}
            hint={folderName(path)}
            title={path}
            onClick={() => open(path)}
          />
        ))}
      </div>
    );
  return (
    <div className="gallery">
      {paths.map((path) => {
        const item = items[path];
        return (
          <button key={path} onClick={() => open(path)} className="tile" title={path}>
            {item === undefined && isPackage(path) ? (
              <Skeleton width="100%" height="auto" />
            ) : (
              <Thumbnail item={item} />
            )}
            <span>
              {assetName(path)}
              <small>{item ? t(item.kind) : fileName(path).split(".").pop()}</small>
            </span>
          </button>
        );
      })}
    </div>
  );
}

/** Placeholders in the shape of a Gallery. */
export function GalleryLoading({ grid }) {
  return (
    <div className={grid ? "gallery" : "loadingList"} role="status" aria-label={t("Loading")}>
      {Array.from({ length: grid ? 48 : 18 }, (_, i) =>
        grid ? (
          <div className="tile" key={i}>
            <Skeleton width="100%" height="auto" />
            <Skeleton width={i % 2 ? "72%" : "55%"} />
            <Skeleton width="35%" height={9} />
          </div>
        ) : (
          <div className="asset" key={i}>
            <Skeleton width={16} height={16} />
            <div style={{ flex: 1 }}>
              <Skeleton width={i % 2 ? "26%" : "19%"} />
              <Skeleton width="43%" height={9} />
            </div>
          </div>
        ),
      )}
    </div>
  );
}
