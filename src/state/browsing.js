// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useMemo, useState } from "react";
import { START, steps } from "./browser";

/** Returns the state of `browser.js`, and each of its steps as a function that takes it. */
export function useBrowser() {
  const [state, setState] = useState(START);
  const act = useMemo(() => {
    const bind = ([name, step]) => [name, (...args) => setState((state) => step(state, ...args))];
    return Object.fromEntries(Object.entries(steps).map(bind));
  }, []);
  return [state, act];
}
