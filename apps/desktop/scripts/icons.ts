// アプリとメニューバーのアイコンを、SVG から作り直す。`pnpm --filter desktop icons`
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "@playwright/test";

const browser = await chromium.launch({ channel: "chrome" });
const draw = async (svg: string, side: number, path: string) => {
  const page = await browser.newPage({ viewport: { width: side, height: side } });
  await page.setContent(
    `<style>body{margin:0}svg{display:block}</style>${readFileSync(svg, "utf8")}`,
  );
  await page.screenshot({ path, omitBackground: true });
  await page.close();
};
const folder = mkdtempSync(join(tmpdir(), "shoclip-icons-"));
await draw("app-icon.svg", 1024, join(folder, "app.png"));
await draw("tray-clip.svg", 44, "src-tauri/icons/tray-clip.png");
await draw("tray-record.svg", 44, "src-tauri/icons/tray-record.png");
await browser.close();

execFileSync("pnpm", ["tauri", "icon", join(folder, "app.png"), "-o", join(folder, "out")]);
for (const name of ["32x32.png", "128x128.png", "128x128@2x.png", "icon.icns"]) {
  execFileSync("cp", [join(folder, "out", name), "src-tauri/icons/"]);
}
rmSync(folder, { recursive: true });
