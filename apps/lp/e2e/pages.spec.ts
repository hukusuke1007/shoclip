import { onRequestGet } from "../functions/index";
import { homeOf, LOCALES, POLICIES, policyOf } from "../src/locales";
import { ANALYTICS_TOKEN, ORIGIN } from "../src/site";
import { expect, fileOf, test } from "./site";

const TOPS = LOCALES.map(homeOf);
const PAGES = [...TOPS, ...POLICIES.map(policyOf), "/404", "/ja/404"];

for (const path of PAGES) {
  test(`${path} の中の場所は、どれもある`, async ({ page }) => {
    await page.goto(path);
    const urls = await page
      .locator("[href], [src], meta[property='og:image']")
      .evaluateAll((all) =>
        all.map((one) =>
          ["href", "src", "content"].map((name) => one.getAttribute(name)).find(Boolean),
        ),
      );
    const inside = urls
      .map((url) => new URL(url ?? "", ORIGIN))
      .filter((url) => url.origin === ORIGIN);
    expect(inside.length).toBeGreaterThan(3);
    expect(inside.filter(({ pathname }) => !fileOf(pathname))).toEqual([]);
  });

  test(`${path} は、どの幅でも横にはみ出さない`, async ({ page }) => {
    await page.goto(path);
    for (const width of [320, 360, 390, 768, 1024, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      const wide = await page.evaluate(() => document.documentElement.scrollWidth);
      expect(wide, `${width}px`).toBeLessThanOrEqual(width);
    }
  });
}

for (const path of TOPS) {
  test(`${path} の絵の文字は、入れ物からはみ出さない`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(path);
    for (const row of await page.locator(".cuts button").all()) {
      await row.click();
      await expect(row).toHaveAttribute("aria-current", "true");
      expect(await page.locator(".stage").evaluateAll(findSpills)).toEqual([]);
    }
  });
}

/** 絵の中の文字のうち、それを囲むいちばん小さい四角から、右にはみ出したもの */
function findSpills(stages: Element[]) {
  return stages.flatMap((stage) => {
    // 切り抜いた絵の四角は、見えない所まで延びるので、同じ絵の文とだけ比べる。文より後に描いた四角は、上に重なる別の窓。
    const boxesOf = (text: Element) =>
      [...stage.querySelectorAll("rect")]
        .filter((one) => one.closest("[clip-path]")?.contains(text) ?? true)
        .filter((one) => one.compareDocumentPosition(text) & Node.DOCUMENT_POSITION_FOLLOWING)
        .map((one) => one.getBoundingClientRect());
    return [...stage.querySelectorAll("text")]
      .filter((text) => {
        const boxes = boxesOf(text);
        const { left, right, top, bottom, width } = text.getBoundingClientRect();
        const around = boxes.filter(
          (box) => box.left <= left && box.right > left && box.top <= top && box.bottom >= bottom,
        );
        const smallest = around.toSorted((a, b) => a.width * a.height - b.width * b.height).at(0);
        return width > 0 && smallest && right > smallest.right;
      })
      .map((text) => text.textContent);
  });
}

test.describe("Linux で開くと", () => {
  test.use({ userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/147.0.0.0" });

  test("キーとコマンドが、Linux 版のものになる", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    // フランス語は、キーの隣の文がいちばん長い。
    await page.setViewportSize({ width: 320, height: 800 });
    await page.goto("/fr/");
    await expect(page.locator(".cuts button").first()).toHaveText(/CtrlShift2$/);
    await expect(page.getByText("Ctrl+Shift+2 pour une vidéo")).toBeVisible();
    await expect(page.locator(".command code")).toHaveText([
      "codex mcp add shoclip -- /usr/bin/shoclip mcp",
      "shoclip record --region 0,0,640,720 -o after.mp4 -- pnpm test:e2e",
    ]);
    const wide = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(wide).toBe(320);
    expect(await page.locator(".stage").evaluateAll(findSpills)).toEqual([]);
  });
});

for (const path of ["/ja/", "/privacy"]) {
  test(`${path} の訪問を、計測の番号があるときだけ数える`, async ({ page }) => {
    await page.goto(path, { waitUntil: "networkidle" });
    const beacons = page.locator("script[data-cf-beacon]");
    await expect(beacons).toHaveCount(ANALYTICS_TOKEN ? 1 : 0);
  });
}

test("JavaScript が動かなくても、読めてダウンロードできる", async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.route("**", (route) =>
    route.fulfill({ path: fileOf(new URL(route.request().url()).pathname) }),
  );
  await page.goto(`${ORIGIN}/ja/`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(/エージェントに渡せる/);
  await expect(page.getByRole("link", { name: "Mac 版をダウンロード" })).toHaveCount(2);
  await expect(page.getByRole("link", { name: "GitHub で見る" })).toBeVisible();
  await context.close();
});

const LANGUAGES: [wanted: string, home: string | null][] = [
  ["ja,en-US;q=0.9", "/ja/"],
  ["en-US,ja;q=0.9", null],
  ["de,fr;q=0.8,en;q=0.5", "/fr/"],
  ["en;q=0.2,pt-BR;q=0.7", "/pt/"],
  ["zh-CN", "/zh-hans/"],
  ["zh-TW", "/zh-hant/"],
  ["zh-Hant-HK", "/zh-hant/"],
  ["de", null],
  ["ja;q=0", null],
  ["", null],
];
for (const [wanted, home] of LANGUAGES) {
  test(`${wanted || "言語を伝えない人"} には ${home ?? "英語"} を見せる`, async () => {
    const request = new Request(`${ORIGIN}/?from=x`, { headers: { "Accept-Language": wanted } });
    const answer = await onRequestGet({ request, next: async () => new Response("en") });
    expect(answer.headers.get("Location")).toBe(home && `${home}?from=x`);
    expect(answer.status).toBe(home ? 302 : 200);
  });
}

test("サイトの中で英語を選んだ人は、ほかの言語に送らない", async () => {
  const headers = { "Accept-Language": "ja", Referer: `${ORIGIN}/ja/` };
  const request = new Request(`${ORIGIN}/`, { headers });
  const answer = await onRequestGet({ request, next: async () => new Response("en") });
  expect(answer.status).toBe(200);
});
