import { expect, test } from "./app";

// 違いは画面の側にあるので、Linux の WebKitGTK だと名乗れば出る。
test.use({
  userAgent:
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15",
});

test("動画の形式と、ゴミ箱のキーは出さない", async ({ page }) => {
  const video = page.getByRole("region", { name: "動画", exact: true });
  await expect(video.getByRole("combobox", { name: "フレームレート" })).toHaveValue("30");
  await expect(video.getByRole("combobox", { name: "形式" })).toHaveCount(0);
  const preview = page.getByRole("region", { name: "プレビュー" });
  await expect(preview.getByRole("combobox", { name: "自動で閉じる" })).toHaveValue("10");
  await expect(preview.getByRole("button")).toHaveCount(0);
});

test("キーは、デスクトップの設定で決める", async ({ page, app }) => {
  const video = page.getByRole("region", { name: "動画", exact: true });
  await video.getByRole("button", { name: /^ショートカット/ }).click();

  await expect.poll(async () => (await app.control()).opened).toEqual(["キーボードショートカット"]);
  await expect(page.getByText("キーを押してください")).toHaveCount(0);
});

test.describe("許可の窓", () => {
  test.use({ hash: "#permission" });

  test("許可はすぐに効くので、開き直しを案内しない", async ({ page, app }) => {
    const heading = page.getByRole("heading");
    await expect(heading).toHaveText("画面の共有を許可してください");
    await page.getByRole("button", { name: "続ける" }).click();

    await expect.poll(() => app.control()).toMatchObject({ asked: 1, reopened: 0 });
    await expect(heading).toHaveText("画面の共有を許可してください");
  });
});
