import babel from "@rolldown/plugin-babel";
import react, { reactCompilerPreset } from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), babel({ presets: [reactCompilerPreset()] })],
  // Rust 側のエラーを消さない。
  clearScreen: false,
  server: {
    // tauri.conf.json の devUrl と揃える。
    port: 1430,
    strictPort: true,
    hmr: { port: 1431 },
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
