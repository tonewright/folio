// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Whether the person asked Windows for less motion.

const asked = matchMedia("(prefers-reduced-motion: reduce)");

export const isCalm = () => asked.matches;

/** Has Lumen still every animation and transition of the page while the person wants that. */
export function followCalm() {
  const tell = () => (document.documentElement.dataset.reduceMotion = isCalm() ? "on" : "off");
  tell();
  asked.addEventListener("change", tell);
}
