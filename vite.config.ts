import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // No tapar los errores de Rust en la terminal.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  // WebView2 (Windows) y WKWebView (macOS 13+).
  build: { target: ["chrome111", "safari16.4"] },
  test: { environment: "jsdom", globals: true },
});
