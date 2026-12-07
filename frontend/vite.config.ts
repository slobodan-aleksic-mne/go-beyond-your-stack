import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  // Small fonts stay files: the API's Content-Security-Policy allows no data: fonts.
  build: { assetsInlineLimit: 0 },
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: [{ find: /^@\//, replacement: "/src/" }],
  },
  server: {
    port: 5173,
    // The Rust API: `cargo run` in backend/.
    proxy: { "/api": "http://localhost:8080" },
  },
});
