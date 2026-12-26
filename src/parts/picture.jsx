// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useRef } from "react";
import { channelPixels } from "../backend/packet";

/** Draws the pixels of a texture's packet: its colours, or one channel as grey. */
export function Picture({ item, channel }) {
  const canvas = useRef();
  useEffect(() => {
    const image = new ImageData(channelPixels(item.bytes, channel), item.width, item.height);
    canvas.current.getContext("2d").putImageData(image, 0, 0);
  }, [item, channel]);
  return <canvas ref={canvas} width={item.width} height={item.height} />;
}
