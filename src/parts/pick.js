// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { faultOf } from "../faults";

/**
 * Lets the person choose a file or a folder in a window of the system. `pick(options, take)` calls `take(path)` unless they
 * cancel. `error` is the fault if the last window did not open, until `forget` is called.
 */
export function usePick() {
  const [error, setError] = useState(null);
  const forget = () => setError(null);
  async function pick(options, take) {
    try {
      const path = await open(options);
      forget();
      if (path) take(path);
    } catch (e) {
      setError(faultOf(e));
    }
  }
  return { pick, error, forget };
}
