/** SNS でリンクを貼ったときに出る画像を、src/pages/Share.tsx から作る。 */
import { join } from "node:path";
import { runnerImport } from "vite";
import { LOCALES } from "../src/locales.ts";
import type * as Share from "../src/pages/Share.tsx";
import { resolve } from "../vite.config.ts";
import { openStudio, ROOT } from "./studio.ts";

const { module } = await runnerImport<typeof Share>(join(ROOT, "src/pages/Share.tsx"), { resolve });
const { origin, browser, close } = await openStudio();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
for (const locale of LOCALES) {
  await page.setContent(module.renderShare(locale, origin), { waitUntil: "networkidle" });
  await page.screenshot({ path: join(ROOT, `public/og/${locale}.jpg`), quality: 90 });
}
await close();
