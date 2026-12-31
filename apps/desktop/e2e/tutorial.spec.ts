import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./app";

test.use({ hash: "#tutorial", viewport: { width: 600, height: 608 } });

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
/** 今見せている場面の行 */
const current = (page: Page) => page.locator(".cuts [aria-current]");
const picture = (page: Page) => page.locator(".stage").evaluate((stage) => stage.innerHTML);
/** 絵の時計を進めながら、絵の中を確かめる。 */
const playing = <T>(page: Page, read: (stage: Locator) => Promise<T>) =>
  expect.poll(
    async () => {
      await page.clock.fastForward(500);
      return read(page.locator(".stage"));
    },
    { intervals: [20] },
  );
const text = (stage: Locator) => stage.textContent();
/** 設定を変えてから、使い方を開き直す。 */
const change = async (page: Page, ...requests: object[]) => {
  await page.evaluate(async (all) => {
    const { __TAURI_INTERNALS__: tauri } = Object(window);
    for (const request of all) await tauri.invoke("call", { request });
  }, requests);
  await page.reload();
};

test("3枚を行き来して、最後に閉じる", async ({ page, app }) => {
  const heading = page.getByRole("heading");
  await expect(heading).toHaveText("ショートカットで撮る");
  await expect(button(page, "戻る")).toHaveCount(0);
  await button(page, "次へ").click();
  await expect(heading).toHaveText("エージェントも撮れる");
  await button(page, "次へ").click();
  await expect(heading).toHaveText("保存先はデスクトップ");
  await button(page, "戻る").click();
  await expect(heading).toHaveText("エージェントも撮れる");
  await button(page, "保存先はデスクトップ").click();
  await expect(button(page, "保存先はデスクトップ")).toHaveAttribute("aria-current", "step");
  expect((await app.control()).closedTutorial).toBe(0);
  await button(page, "はじめる").click();
  await expect.poll(async () => (await app.control()).closedTutorial).toBe(1);
});

test("Return でも進める", async ({ page, app }) => {
  const heading = page.getByRole("heading");
  await expect(heading).toHaveText("ショートカットで撮る");
  await page.keyboard.press("Enter");
  await expect(heading).toHaveText("エージェントも撮れる");
  // ボタンの上では、そのボタンだけを押す。
  await button(page, "戻る").press("Enter");
  await expect(heading).toHaveText("ショートカットで撮る");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await expect(heading).toHaveText("保存先はデスクトップ");
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await app.control()).closedTutorial).toBe(1);
});

test("絵は自分で進み、行を押すとその場面から見せる", async ({ page }) => {
  // 絵の時間だけを進め、場面が来るまでの何秒かを待たない。
  await page.clock.install();
  await page.reload();
  await expect(current(page)).toHaveText("画像⇧⌘1");
  const first = await picture(page);
  await expect.poll(() => picture(page)).not.toBe(first);

  await button(page, "キーの変更 設定 › 撮影").click();
  await expect(current(page)).toHaveText("キーの変更設定 › 撮影");
  await playing(page, text).toContain("キーを押してください");
  await button(page, "動画 ⇧ ⌘ 2").click();
  await expect(current(page)).toHaveText("動画⇧⌘2");
  await playing(page, text).toContain("停止");
  await button(page, "エージェントに渡す ドラッグ＆ドロップ").click();
  await expect(current(page)).toHaveText("エージェントに渡すドラッグ＆ドロップ");
  await playing(page, text).toContain("エージェント");
  await playing(page, text).toContain("グラフを青にして");

  await button(page, "保存先はデスクトップ").click();
  await expect(current(page)).toHaveText("画像デスクトップ");
  // 保存先を変えた後に撮ったものは、変えた先のフォルダに入る。
  await button(page, "保存先の変更 設定 › 撮影").click();
  await playing(page, (stage) => stage.locator(".folder").count()).toBe(2);
  await playing(page, text).toContain("ダウンロード");
});

test("設定で変えたキーと保存先を出す", async ({ page }) => {
  const shortcut = { control: true, option: false, shift: false, command: true, key: "F12" };
  await change(
    page,
    { type: "set-shortcut", kind: "image", shortcut },
    { type: "set-folder", kind: "image", folder: "downloads" },
  );
  await expect(page.locator(".cuts kbd")).toHaveText(["⌃", "⌘", "F12", "⇧", "⌘", "2"]);
  await expect(page.locator(".stage")).toContainText("F12");
  await button(page, "保存先はデスクトップ").click();
  await expect(button(page, "画像 ダウンロード")).toBeVisible();
  await expect(button(page, "動画 デスクトップ")).toBeVisible();
});

test.describe("MCP の登録", () => {
  test.beforeEach(({ page }) => button(page, "エージェントも撮れる").click());

  test("エージェントを選び、その場でターミナルで実行できる", async ({ page, app }) => {
    const path = "'/Applications/ShoClip.app/Contents/MacOS/shoclip'";
    const commands = [
      ["Codex", "codex mcp add"],
      ["Claude Code", "claude mcp add --scope user"],
      ["Antigravity", "agy mcp add"],
      ["Grok Build", "grok mcp add --scope user"],
      ["OpenCode", "opencode mcp add --global"],
    ].map(([name, command]) => [name, `${command} shoclip -- ${path} mcp`]);
    for (const [name, command] of commands) {
      await page.getByRole("radio", { name }).check();
      await expect(page.getByText(command, { exact: true })).toBeVisible();
      await button(page, "ターミナルで実行").click();
      await expect.poll(async () => (await app.control()).ran.at(-1)).toContain(`\n${command}\n`);
      await button(page, "コピー").click();
      await expect(button(page, "コピー済み")).toBeVisible();
      expect((await app.control()).copied).toBe(command);
    }
  });

  test("ターミナルを開けなければ、そう伝える", async ({ page, app }) => {
    await app.control({ refusesTerminal: true });
    await button(page, "ターミナルで実行").click();
    await expect(page.getByRole("alert")).toHaveText("ターミナルを開けませんでした");
    await page.getByRole("radio", { name: "Claude Code" }).check();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
});

test.describe("視差効果を減らしているとき", () => {
  test.use({ contextOptions: { reducedMotion: "reduce" } });

  test("絵を動かさず、場面ごとの1枚を見せる", async ({ page }) => {
    await expect(current(page)).toHaveText("画像⇧⌘1");
    const first = await picture(page);
    await page.waitForTimeout(300);
    expect(await picture(page)).toBe(first);
    expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
    await button(page, "動画 ⇧ ⌘ 2").click();
    await expect(current(page)).toHaveText("動画⇧⌘2");
    expect(await picture(page)).not.toBe(first);
  });

  for (const language of ["en", "fr", "pt", "it", "es", "ja", "ko", "zh-Hans", "zh-Hant"]) {
    test(`文が欠けず、はみ出さない（${language}）`, async ({ page }) => {
      await change(page, { type: "set-language", language });
      await expect(page.locator(`div[lang=${language}]`)).toBeVisible();
      for (const at of [0, 1, 2]) {
        await page.locator("nav button").nth(at).click();
        for (const part of await page.locator(".cuts button, [name=agent]").all()) {
          await part.click();
          const found = await page.getByRole("main").evaluate((main) => {
            const stage = main.querySelector(".stage")?.getBoundingClientRect() ?? new DOMRect();
            const boxes = [...main.querySelectorAll(".words p, .cuts span, label, button")];
            const written = [...main.querySelectorAll(".stage text")].map((one) => {
              const { left, right } = one.getBoundingClientRect();
              return left >= stage.left && right <= stage.right;
            });
            const foot = main.querySelector("footer")?.getBoundingClientRect();
            const last = main.querySelector(".cuts, .register")?.getBoundingClientRect();
            return {
              // 文が折り返すと、枚によって下の部品の場所が変わる。
              words: main.querySelector(".words")?.clientHeight,
              scrolls: document.documentElement.scrollHeight > innerHeight,
              wide: boxes.filter((one) => one.scrollWidth > one.clientWidth && one.clientWidth > 0)
                .length,
              // 右端は、絵の右端に揃える。
              outside: boxes.filter((one) => one.getBoundingClientRect().right > stage.right + 1)
                .length,
              cut: written.filter((fits) => !fits).length,
              overlaps: Number(last?.bottom) > Number(foot?.top),
            };
          });
          const good = { words: 51, scrolls: false, wide: 0, outside: 0, cut: 0, overlaps: false };
          expect({ language, at, ...found }).toEqual({ language, at, ...good });
        }
      }
    });
  }
});
