import type { Locator } from "@playwright/test";
import { expect, test } from "./site";

/** 0.6秒の間に、絵が動いたか */
async function moves(stage: Locator) {
  const before = await stage.innerHTML();
  await stage.page().waitForTimeout(600);
  return before !== (await stage.innerHTML());
}

test("言語を選ぶと、その言語のページに移る", async ({ page }) => {
  await page.goto("/ja/");
  await page.getByLabel("表示言語").selectOption("🇫🇷 Français");
  await expect(page).toHaveURL("/fr/");
  await expect(page.getByLabel("Langue")).toHaveValue("/fr/");
  await page.getByLabel("Langue").selectOption("🇺🇸 English");
  await expect(page).toHaveURL("/");
});

test("明るさは、選ぶまで OS に合わせ、選んだ後は覚えておく", async ({ page }) => {
  const root = page.locator("html");
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/ja/");
  await expect(root).toHaveAttribute("data-look", "dark");
  await page.emulateMedia({ colorScheme: "light" });
  await expect(root).toHaveAttribute("data-look", "light");

  await page.getByRole("button", { name: "ダークモードにする" }).click();
  await expect(root).toHaveAttribute("data-look", "dark");
  await expect(root).toHaveCSS("background-color", "rgb(30, 30, 31)");
  await page.goto("/ja/privacy");
  await expect(root).toHaveAttribute("data-look", "dark");
  await page.goto("/ja/");
  await page.getByRole("button", { name: "ライトモードにする" }).click();
  await expect(root).toHaveAttribute("data-look", "light");
});

test("よくある質問は、押すと開閉し、ほかの答えは閉じない", async ({ page }) => {
  await page.goto("/ja/");
  const first = page.getByText("ShoClip が、撮ったものをどこかへ送ることはありません。");
  const last = page.getByText("録れません。");
  await expect(first).toBeVisible();
  await expect(last).toBeHidden();
  await page.getByText("音声も録れますか？").click();
  await expect(last).toBeVisible();
  await expect(first).toBeVisible();
  await page.getByText("撮ったものは、どこかに送られますか？").click();
  await expect(first).toBeHidden();
  await expect(last).toBeVisible();
});

test("見えている絵だけが動き、行を押すとその場面に移る", async ({ page }) => {
  await page.goto("/ja/");
  const stages = page.locator(".stage");
  await expect(stages).toHaveCount(4);
  await expect.poll(() => moves(stages.first())).toBe(true);
  expect(await moves(stages.last())).toBe(false);

  const row = page.getByRole("button", { name: "エージェントも撮って確かめる" });
  await expect(row).not.toHaveAttribute("aria-current");
  await row.click();
  await expect(row).toHaveAttribute("aria-current", "true");

  await stages.last().scrollIntoViewIfNeeded();
  await expect.poll(() => moves(stages.last())).toBe(true);
  await expect.poll(() => moves(stages.first())).toBe(false);
  // 見えなくなった絵は、初めの場面に戻る。
  await expect(page.locator(".cuts [aria-current]")).toHaveText(/動画を撮る/);
});

test("動きを減らす設定では、止めた絵を見せる", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/ja/");
  const stage = page.locator(".stage").first();
  expect(await moves(stage)).toBe(false);
  await page.getByRole("button", { name: "エージェントに渡す" }).click();
  await expect(stage.getByText("横からすっと出して")).toBeAttached();
  expect(await moves(stage)).toBe(false);
  await page.locator(".last").scrollIntoViewIfNeeded();
  await expect(page.locator(".pick")).toHaveCount(0);
});

test("締めは、範囲を選んでから、カニがダウンロードを差し出す", async ({ page }) => {
  await page.goto("/ja/");
  const pick = page.locator(".pick");
  await page.locator(".row").last().scrollIntoViewIfNeeded();
  await expect(pick).toHaveCSS("width", "2px");
  await page.locator(".last").scrollIntoViewIfNeeded();
  await expect(page.locator(".card")).toHaveCSS("opacity", "0");
  await expect(page.locator(".card")).toHaveCSS("opacity", "1");
  await expect(pick).toHaveCount(0);
});

test("選んだエージェントに登録するコマンドを、コピーできる", async ({ page }) => {
  // 動かしている人のクリップボードを書き換えない。
  await page.addInitScript(() => {
    const value = {
      writeText: async (text: string) => {
        document.documentElement.dataset.copied = text;
      },
    };
    Object.defineProperty(navigator, "clipboard", { value });
  });
  await page.goto("/ja/");
  const command = page.locator(".tabs + .command");
  await expect(command.locator("code")).toHaveText(/^codex mcp add shoclip -- /);
  await page.getByRole("button", { name: "Claude Code" }).click();
  const added =
    "claude mcp add --scope user shoclip -- /Applications/ShoClip.app/Contents/MacOS/shoclip mcp";
  await expect(command.locator("code")).toHaveText(added);
  await command.getByRole("button", { name: "コピー" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-copied", added);
  await expect(command.getByRole("button")).toHaveText("コピー済み");
  await expect(command.getByRole("button")).toHaveText("コピー");
});
