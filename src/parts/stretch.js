// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

/** Returns `width` made larger `by` pixels, but not smaller than `least`, nor by more than the `room` beside it. */
export const stretched = (width, by, { least, room }) =>
  Math.round(Math.max(least, Math.min(width + by, width + Math.max(0, room))));
