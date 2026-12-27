// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { diagnostic } from "../i18n";

/**
 * Lets the person choose a file or a folder in a window of the system. `pick(options, take)` calls `take(path)` unless they
 * cancel. `error` is why the last window did not open, until `forget` is called.
 */
export function usePick() {
  const [error, setError] = useState("");
  const forget = () => setError("");
  async function pick(options, take) {
    try {
      const path = await open(options);
      forget();
      if (path) take(path);
    } catch (e) {
      setError(diagnostic(String(e)));
    }
  }
  return { pick, error, forget };
}
