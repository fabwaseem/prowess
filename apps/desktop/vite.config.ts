import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 5183, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  // The page may load only files of its own.
  // It is read from the disk, not over a network, so one file of this size is fine.
  build: { assetsInlineLimit: 0, chunkSizeWarningLimit: 700 },
  test: { environment: "jsdom" },
});
