import { join } from "node:path";
import { chromium } from "@playwright/test";
import { createServer } from "vite";

export const ROOT = join(import.meta.dirname, "..");

/** `src/pages` の部品を、サイトと同じ CSS で絵にする場所。`origin` は、CSS と画像を読む開発用サーバー。 */
export async function openStudio() {
  const server = await createServer({
    configFile: join(ROOT, "vite.config.ts"),
    // 使う途中で見つかると、開発用サーバーがページを読み直し、絵を作れなくなる。
    optimizeDeps: { include: ["react-dom/server"] },
  });
  await server.listen();
  const [origin] = server.resolvedUrls?.local ?? [];
  const browser = await chromium.launch({ channel: "chrome" });
  const close = async () => {
    await browser.close();
    await server.close();
  };
  return { origin, browser, close };
}
