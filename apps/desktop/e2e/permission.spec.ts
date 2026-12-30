import { expect, test } from "./app";

test.use({ hash: "#permission" });

test("許可を頼んだら、開き直す案内に変わる", async ({ page, app }) => {
  await expect(page.getByRole("heading")).toHaveText("画面収録を許可してください");
  await page.getByRole("button", { name: "システム設定を開く" }).click();
  await expect(page.getByRole("heading")).toHaveText("ShoClip を開き直してください");
  await page.getByRole("button", { name: "開き直す" }).click();

  await expect.poll(() => app.control()).toMatchObject({ asked: 1, reopened: 1, closed: 0 });
});

test("後にできる", async ({ page, app }) => {
  await page.getByRole("button", { name: "あとで" }).click();

  await expect.poll(() => app.control()).toMatchObject({ asked: 0, closed: 1 });
});
