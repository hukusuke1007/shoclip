// アプリとメニューバーのアイコンを、SVG から作り直す。`pnpm --filter desktop icons`
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "@playwright/test";

/** 動くカニの、1回りのコマの数。`shoclip_core::motion::FRAMES` と揃える */
const FRAMES = 36;
const CLAW = /<g id="claw">(<path d=")[^"]+(".*?)<\/g>\s*<use [^>]+>/s;

/** ハサミの中心の周りに、`point` を `degrees` 度だけ回す */
const turn = ([x, y]: [number, number], degrees: number) => {
  const [cx, cy, angle] = [4.9, 7, (degrees * Math.PI) / 180];
  const [sin, cos] = [Math.sin(angle), Math.cos(angle)];
  return `${cx + (x - cx) * cos - (y - cy) * sin} ${cy + (x - cx) * sin + (y - cy) * cos}`;
};

/** 片方のハサミ。`up` は 1 で最も高く上げる。上げている間に、2回ちょきちょきと閉じる。0 なら `tray-clip.svg` と同じ形 */
const claw = (up: number, [open, rest]: string[], mirror: string) => {
  const raised = Math.max(up, 0) ** 2;
  // 半分の高さで閉じ、最も高い所では、初めの形より大きく開く。閉じ切ると、ただの丸に見える。
  const closed = 64 * raised * (1 - raised) - 9 * raised ** 2;
  const [from, to] = [turn([7.41, 4.46], -closed), turn([4.78, 3.51], closed)];
  return `<g transform="${mirror} translate(0 ${-1.4 * up})">${open}M4.86 7.39 ${from}A3.5 3.5 0 1 1 ${to}Z${rest}</g>`;
};

/** 左右のハサミを、交互に持ち上げて鳴らす。`time` は1回りのうちの割合で、0 なら止まった形と同じ */
const crabAt = (svg: string, time: number) => {
  const wave = Math.sin(2 * Math.PI * time);
  const hop = 0.4 * (1 - Math.cos(4 * Math.PI * time));
  const moved = svg.replace(
    CLAW,
    (_, ...parts: string[]) => claw(wave, parts, "") + claw(-wave, parts, "matrix(-1 0 0 1 24 0)"),
  );
  // 切り抜きの名前が重ならないようにする。
  return moved
    .replaceAll(/(id="|#)crab/g, `$1crab-${Math.round(time * FRAMES)}`)
    .replace("<rect ", `<rect transform="translate(0 ${-hop})" `);
};

const browser = await chromium.launch({ channel: "chrome" });
const draw = async (svgs: string[], side: number, path: string) => {
  const viewport = { width: side * svgs.length, height: side };
  const page = await browser.newPage({ viewport });
  await page.setContent(
    `<style>body{margin:0;display:flex}svg{display:block;width:${side}px}</style>${svgs.join("")}`,
  );
  await page.screenshot({ path, omitBackground: true });
  await page.close();
};
const folder = mkdtempSync(join(tmpdir(), "shoclip-icons-"));
const crab = readFileSync("tray-clip.svg", "utf8");
if (!CLAW.test(crab)) throw new Error("tray-clip.svg に、動かすハサミが見つからない");
const moving = Array.from({ length: FRAMES }, (_, index) => crabAt(crab, index / FRAMES));
await draw([readFileSync("app-icon.svg", "utf8")], 1024, join(folder, "app.png"));
await draw([crab], 44, "src-tauri/icons/tray-clip.png");
await draw(moving, 44, "src-tauri/icons/tray-clip-moving.png");
await browser.close();

execFileSync("pnpm", ["tauri", "icon", join(folder, "app.png"), "-o", join(folder, "out")]);
for (const name of ["32x32.png", "128x128.png", "128x128@2x.png", "icon.icns"]) {
  execFileSync("cp", [join(folder, "out", name), "src-tauri/icons/"]);
}
rmSync(folder, { recursive: true });
