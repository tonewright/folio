// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { defineConfig } from "vite";

export default defineConfig({
  esbuild: { jsx: "automatic" },
  // Lumen and Scena are linked folders with packages of their own. Two copies of React would not share a state.
  resolve: { dedupe: ["react", "react-dom", "lucide-react"] },
  // The page is read from the program itself, so one file of this size costs nothing to load.
  build: { target: "es2022", chunkSizeWarningLimit: 1000 },
});
