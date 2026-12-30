import type { Page } from "@playwright/test";
import { expect, test } from "./app";

test.use({ hash: "#general" });

const design = (page: Page) => page.getByRole("region", { name: "デザイン" });
const look = (page: Page, name: string) => design(page).getByRole("radio", { name, exact: true });

test("明るさを選ぶと、すぐに変わり、開き直しても残る", async ({ page, app }) => {
  await expect(look(page, "自動")).toBeChecked();
  expect((await app.control()).appearance).toBeNull();

  await look(page, "ダーク").click();
  await expect(look(page, "ダーク")).toBeChecked();
  expect((await app.control()).appearance).toBe("dark");
  await page.reload();
  await expect(look(page, "ダーク")).toBeChecked();

  await look(page, "ダーク").press("ArrowLeft");
  await expect(look(page, "ライト")).toBeChecked();
  expect((await app.control()).appearance).toBe("light");
  await look(page, "自動").click();
  await expect(look(page, "自動")).toBeChecked();
  expect((await app.control()).appearance).toBeNull();
});

test("縮図の色は、実際の画面と同じ", async ({ page }) => {
  for (const [colorScheme, name] of [
    ["light", "ライト"],
    ["dark", "ダーク"],
  ] as const) {
    await page.emulateMedia({ colorScheme });
    const picture = design(page).locator("label", { hasText: name }).locator(`.${colorScheme}`);
    const palette = await picture.evaluate((one) => {
      const colors = ["panel", "side", "control-hover", "line", "off", "action"];
      const read = (from: Element) =>
        colors.map((color) => getComputedStyle(from).getPropertyValue(`--${color}`).trim());
      return { small: read(one), real: read(document.documentElement) };
    });
    expect(palette.small).toEqual(palette.real);
    expect(palette.small).not.toContain("");
  }
});
