/** README に載せる動く絵を、公式サイトの絵から作る。libwebp の img2webp が要る（brew install webp）。 */
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";
import { runnerImport } from "vite";
import { type Locale, LOCALES } from "../src/locales.ts";
import type * as Frames from "../src/pages/Frames.tsx";
import { resolve } from "../vite.config.ts";
import { openStudio, ROOT } from "./studio.ts";

/** 1コマの長さ（ミリ秒）と、絵の幅 */
const [STEP, WIDTH] = [80, 552];

const { module } = await runnerImport<typeof Frames>(join(ROOT, "src/pages/Frames.tsx"), {
  resolve,
});
const { origin, browser, close } = await openStudio();

async function draw(locale: Locale) {
  const page = await browser.newPage({
    viewport: { width: WIDTH, height: WIDTH },
    deviceScaleFactor: 2,
  });
  await page.goto(origin);
  await page.setContent(
    `<html lang="${locale}"><link rel="stylesheet" href="/style/share.css">
    <style>body { display: block; padding: 0; height: auto; }</style><body></body></html>`,
    { waitUntil: "networkidle" },
  );
  for (const reel of module.REELS) {
    const work = join(ROOT, "../../target/readme", locale, reel.name);
    mkdirSync(work, { recursive: true });
    const frames: string[] = [];
    for (let time = 0; time < reel.length * 1000; time += STEP) {
      await page.evaluate(
        (html) => {
          document.body.innerHTML = html;
        },
        module.renderFrame(locale, reel, time / 1000),
      );
      const path = join(work, `${time}.png`);
      await page.locator(".stage").screenshot({ path, omitBackground: true });
      frames.push(path);
    }
    const options = ["-loop", "0", "-d", String(STEP), "-lossless"];
    const to = join(ROOT, `../../docs/images/${reel.name}.${locale}.webp`);
    execFileSync("img2webp", [...options, ...frames, "-o", to]);
  }
}

const chosen = process.argv.slice(2);
await Promise.all(LOCALES.filter((one) => !chosen.length || chosen.includes(one)).map(draw));
await close();
