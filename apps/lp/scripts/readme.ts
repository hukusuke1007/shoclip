/** README に載せる動く絵を、公式サイトの絵から作る。libwebp の img2webp が要る（brew install webp）。 */
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";
import { type Locale, LOCALES } from "../src/locales.ts";
import type * as Frames from "../src/pages/Frames.tsx";
import { openStudio, ROOT } from "./studio.ts";

/** 1コマの長さ（ミリ秒）と、GitHub の README の幅。広い絵は、この幅に縮める。 */
const [STEP, WIDE] = [80, 840];

const { origin, browser, close } = await openStudio();

async function draw(locale: Locale) {
  const page = await browser.newPage({
    viewport: { width: WIDE, height: WIDE },
    deviceScaleFactor: 2,
  });
  await page.goto(origin);
  await page.setContent(
    `<html lang="${locale}"><link rel="stylesheet" href="/style/share.css">
    <style>body { display: block; padding: 0; height: auto; }</style><body></body></html>`,
    { waitUntil: "networkidle" },
  );
  // 文の幅を測って描くので、Node ではなくページの中で作る。
  const frames = await page.evaluateHandle(
    (path): Promise<typeof Frames> => import(path),
    "/pages/Frames.tsx",
  );
  const reels = await frames.evaluate(({ REELS }) =>
    Object.entries(REELS).map(([name, { length, view }]) => ({ name, length, width: view.width })),
  );
  for (const { name, length, width } of reels) {
    // 画面の幅は変えない。狭くすると、スマホ用に切り取った絵になる。
    await page.evaluate(
      (to) => {
        document.body.style.width = `${to}px`;
      },
      Math.min(WIDE, width),
    );
    const work = join(ROOT, "../../target/readme", locale, name);
    mkdirSync(work, { recursive: true });
    const files: string[] = [];
    for (let time = 0; time < length * 1000; time += STEP) {
      await frames.evaluate(
        ({ renderFrame }, frame) => {
          document.body.innerHTML = renderFrame(...frame);
        },
        [locale, name, time / 1000] as const,
      );
      const path = join(work, `${time}.png`);
      await page.locator(".stage").screenshot({ path, omitBackground: true });
      files.push(path);
    }
    const options = ["-loop", "0", "-d", String(STEP), "-lossless"];
    const to = join(ROOT, `../../docs/images/${name}.${locale}.webp`);
    execFileSync("img2webp", [...options, ...files, "-o", to]);
  }
}

const chosen = process.argv.slice(2);
await Promise.all(LOCALES.filter((one) => !chosen.length || chosen.includes(one)).map(draw));
await close();
