// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

/** How many bones move each vertex. */
const HELD = 8;

/**
 * Returns `mesh` with corners of its own for each triangle. Each corner's colour is red, green or blue, so a shading can tell
 * how near a point is to each edge.
 */
export function cornersOf(mesh) {
  const { space, positions, normals, skin, indices, box } = mesh;
  const corners = indices.length;
  const place = new Float32Array(corners * 3);
  const facing = normals && new Int8Array(corners * 4);
  const colours = new Uint8Array(corners * 4);
  const held = skin && { joints: new Uint16Array(corners * HELD), weights: new Uint8Array(corners * HELD) };
  for (let i = 0; i < corners; i++) {
    const vertex = indices[i];
    for (let axis = 0; axis < 3; axis++) place[i * 3 + axis] = positions[vertex * 3 + axis];
    if (facing) for (let axis = 0; axis < 4; axis++) facing[i * 4 + axis] = normals[vertex * 4 + axis];
    for (let at = 0; held && at < HELD; at++) {
      held.joints[i * HELD + at] = skin.joints[vertex * HELD + at];
      held.weights[i * HELD + at] = skin.weights[vertex * HELD + at];
    }
    colours[i * 4 + (i % 3)] = colours[i * 4 + 3] = 255;
  }
  return { space, positions: place, normals: facing, colours, skin: held, indices: Uint32Array.from(indices, (_, i) => i), box };
}
