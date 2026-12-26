import { defineConfig } from "vite";
export default defineConfig({
  esbuild: { jsx: "automatic" },
  resolve: { dedupe: ["react", "react-dom", "lucide-react"] },
  build: { target: "es2022" },
});
