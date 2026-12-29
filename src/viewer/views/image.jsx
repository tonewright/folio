// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { readImage } from "../../backend/backend";
import { count } from "../../i18n";
import { fileName } from "../../paths";
import { Facts, Loaded } from "../loaded";
import { Unavailable } from "../unavailable";
import { SMALL } from "./picture";
import "./stage.css";

function Image({ item, file }) {
  const [url, setUrl] = useState();
  const [size, setSize] = useState(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    const url = URL.createObjectURL(new Blob([item.bytes], { type: item.media }));
    setUrl(url);
    setFailed(false);
    return () => URL.revokeObjectURL(url);
  }, [item]);
  if (failed) return <Unavailable fault={{ code: "damaged-picture", cause: null }} file={file} />;
  return (
    <div className="stage" data-of="picture" data-small={(size && size[0] < SMALL) || undefined}>
      <Facts>{size?.map(count).join(" × ")}</Facts>
      {url && (
        <img
          src={url}
          alt={fileName(file.path)}
          onError={() => setFailed(true)}
          onLoad={({ target }) => setSize([target.naturalWidth, target.naturalHeight])}
        />
      )}
    </div>
  );
}

/** A picture file, such as a PNG. */
export const ImageView = ({ session, file }) => (
  <Loaded session={session} file={file} load={readImage}>
    {(item, file) => <Image item={item} file={file} />}
  </Loaded>
);
