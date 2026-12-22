import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 5183, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  // The page may load only files of its own.
  build: { assetsInlineLimit: 0 },
  test: { environment: "jsdom" },
});
