import { execFileSync } from "node:child_process";
import { globSync } from "node:fs";
import { join } from "node:path";
import { defineConfig, type Plugin, runnerImport } from "vite";
import type * as Pages from "./src/pages/index.tsx";

const root = join(import.meta.dirname, "src");
export const resolve = { alias: { "@app": join(import.meta.dirname, "../desktop/src") } };

/** src に置いた HTML の中身を、src/pages の部品から作る。 */
async function loadPages(): Promise<Plugin> {
  const { module, dependencies } = await runnerImport<typeof Pages>(join(root, "pages/index.tsx"), {
    resolve,
  });
  const { render, sitemap } = module;
  return {
    name: "shoclip-pages",
    transformIndexHtml: { order: "pre", handler: (loads, { path }) => render(path, loads) },
    generateBundle() {
      // サイトを最後に変えた日
      const updated = execFileSync(
        "git",
        ["log", "-1", "--format=%cs", "--", import.meta.dirname],
        { encoding: "utf8" },
      ).trim();
      this.emitFile({ type: "asset", fileName: "sitemap.xml", source: sitemap(updated) });
    },
    // 部品と文を変えたら、HTML も作り直す。
    configureServer(server) {
      server.watcher.on("change", (file) => {
        if (dependencies.includes(file)) void server.restart();
      });
    },
  };
}

export default defineConfig(async () => ({
  root,
  publicDir: "../public",
  resolve,
  // src に置いた HTML は、そのままの場所のページになる。
  input: globSync("**/*.html", { cwd: root }).map((page) => join(root, page)),
  plugins: [await loadPages()],
  // アプリの 1430 と 1431 を避ける。
  server: { port: 1432, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true },
}));
