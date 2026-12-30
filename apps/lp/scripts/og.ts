/** SNS でリンクを貼ったときに出る画像を、src/pages/Share.tsx から作る。 */
import { join } from "node:path";
import { chromium } from "@playwright/test";
import { createServer, runnerImport } from "vite";
import { LOCALES } from "../src/locales.ts";
import type * as Share from "../src/pages/Share.tsx";
import { resolve } from "../vite.config.ts";

const root = join(import.meta.dirname, "..");
const { module } = await runnerImport<typeof Share>(join(root, "src/pages/Share.tsx"), { resolve });
const server = await createServer({ configFile: join(root, "vite.config.ts") });
await server.listen();
const [origin] = server.resolvedUrls?.local ?? [];
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
for (const locale of LOCALES) {
  await page.setContent(module.renderShare(locale, origin), { waitUntil: "networkidle" });
  await page.screenshot({ path: join(root, `public/og/${locale}.jpg`), quality: 90 });
}
await browser.close();
await server.close();
