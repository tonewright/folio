// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { channelPixels, readPacket, readPackets } from "../src/backend/packet.js";

function write(header, body) {
  const json = Buffer.from(JSON.stringify(header));
  const length = Buffer.alloc(4);
  length.writeUInt32LE(json.length);
  return Buffer.concat([length, json, Buffer.from(body)]);
}
/** Returns `bytes` as a view that does not start its buffer. */
const view = (bytes) => new Uint8Array([9, 9, 9, ...bytes]).subarray(3);

test("a packet gives its header and the bytes after it", () => {
  const item = readPacket(view(write({ kind: "Texture", name: "Élan" }, [1, 2, 3])));
  assert.deepEqual({ ...item, bytes: [...item.bytes] }, { kind: "Texture", name: "Élan", bytes: [1, 2, 3] });
});

test("each thumbnail goes to its path, and an unreadable one is null", () => {
  const packets = [write({ kind: "A" }, [7]), Buffer.alloc(0), write({ kind: "B" }, [])];
  const lengths = packets.map((packet) => {
    const length = Buffer.alloc(4);
    length.writeUInt32LE(packet.length);
    return length;
  });
  const items = readPackets(view(Buffer.concat(packets.flatMap((packet, i) => [lengths[i], packet]))), ["a", "x", "b"]);
  assert.deepEqual([items.a.kind, items.a.bytes.byteLength, items.x, items.b.kind], ["A", 1, null, "B"]);
});

test("a texture shows its colours, or one channel as grey, and is always opaque", () => {
  const bytes = view([10, 20, 30, 40]);
  for (const [channel, pixel] of [
    ["RGB", [10, 20, 30, 255]],
    ["R", [10, 10, 10, 255]],
    ["G", [20, 20, 20, 255]],
    ["B", [30, 30, 30, 255]],
    ["A", [40, 40, 40, 255]],
  ])
    assert.deepEqual([...channelPixels(bytes, channel)], pixel, channel);
  assert.deepEqual([...bytes], [10, 20, 30, 40]);
});
