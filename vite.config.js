// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { defineConfig } from "vite";
import about from "./package.json" with { type: "json" };

export default defineConfig({
  define: { __VERSION__: JSON.stringify(about.version) },
  // Lumen and Scena are linked folders with packages of their own. Two copies of React would not share a state.
  resolve: { dedupe: ["react", "react-dom", "lucide-react"] },
  // The page is read from the program itself, so one file of this size costs nothing to load.
  build: { target: "es2022", chunkSizeWarningLimit: 1000 },
});
