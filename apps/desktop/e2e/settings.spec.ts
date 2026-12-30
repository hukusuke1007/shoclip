import type { Page } from "@playwright/test";
import { expect, test } from "./app";

const popup = (page: Page, name: string) => page.getByRole("combobox", { name, exact: true });
const shortcut = (page: Page) => page.getByRole("button", { name: /^録画のショートカット/ });
const imageShortcut = (page: Page) => page.getByRole("button", { name: /^画像のショートカット/ });

test("初めの設定は、MP4、30 fps、デスクトップ、⇧⌘6 と ⇧⌘7", async ({ page }) => {
  await expect(popup(page, "動画の形式")).toHaveValue("mp4");
  await expect(popup(page, "フレームレート")).toHaveValue("30");
  await expect(popup(page, "保存先")).toHaveValue("desktop");
  await expect(shortcut(page)).toHaveText("⇧⌘6");
  await expect(imageShortcut(page)).toHaveText("⇧⌘7");
  await expect(page.getByRole("checkbox", { name: "ログイン時に開く" })).not.toBeChecked();
});

test("形式を変えると選べるフレームレートが変わり、開き直しても残る", async ({ page }) => {
  await popup(page, "フレームレート").selectOption("60");
  await expect(popup(page, "フレームレート")).toHaveValue("60");
  await popup(page, "動画の形式").selectOption("gif");
  await expect(popup(page, "フレームレート").locator("option")).toHaveText(["10 fps", "20 fps"]);
  await popup(page, "フレームレート").selectOption("10");
  await expect(popup(page, "フレームレート")).toHaveValue("10");

  await page.reload();
  await expect(popup(page, "動画の形式")).toHaveValue("gif");
  await expect(popup(page, "フレームレート")).toHaveValue("10");
  await popup(page, "動画の形式").selectOption("mp4");
  await expect(popup(page, "フレームレート")).toHaveValue("60");
});

test("保存先に、ほかのフォルダを選べる", async ({ page, app }) => {
  // 取り消したら、変わらない。
  await popup(page, "保存先").selectOption("pick");
  await expect(popup(page, "保存先")).toHaveValue("desktop");

  await app.control({ picked: "clips" });
  await popup(page, "保存先").selectOption("pick");
  await expect(popup(page, "保存先").locator("option:checked")).toHaveText("clips");
  await popup(page, "保存先").selectOption("movies");
  await expect(popup(page, "保存先")).toHaveValue("movies");
});

test("ショートカットは、押したキーに変わる", async ({ page, app }) => {
  await shortcut(page).click();
  await expect(shortcut(page)).toHaveText("キーを押してください");
  // 待つ間に今のキーを押しても、録画を始めない。
  await expect.poll(async () => (await app.control()).shortcuts).toEqual([]);

  await page.keyboard.press("Alt+Shift+KeyR");
  await expect(shortcut(page)).toHaveText("⌥⇧R");
  expect((await app.control()).shortcuts).toEqual(["⌥⇧R", "⇧⌘7"]);
});

test("画像のショートカットは、録画のものと別に変わる", async ({ page, app }) => {
  await imageShortcut(page).click();
  // 待つ間は、もう片方のキーも効かない。
  await expect.poll(async () => (await app.control()).shortcuts).toEqual([]);
  await page.keyboard.press("Meta+Shift+Digit6");
  await expect(page.getByRole("alert")).toHaveText(
    "もう片方のショートカットと同じキーです。\n今は ⇧⌘7 のままです",
    { useInnerText: true },
  );
  await expect(shortcut(page)).toHaveText("⇧⌘6");

  await imageShortcut(page).click();
  await page.keyboard.press("Control+Alt+KeyS");
  await expect(imageShortcut(page)).toHaveText("⌃⌥S");
  await expect(shortcut(page)).toHaveText("⇧⌘6");
  expect((await app.control()).shortcuts).toEqual(["⇧⌘6", "⌃⌥S"]);
});

test("片方がキーを待つ間にもう片方を押すと、待つ方が移る", async ({ page, app }) => {
  await shortcut(page).click();
  await imageShortcut(page).click();
  await expect(shortcut(page)).toHaveText("⇧⌘6");
  await expect(imageShortcut(page)).toHaveText("キーを押してください");

  await page.keyboard.press("Alt+Shift+KeyR");
  await expect(imageShortcut(page)).toHaveText("⌥⇧R");
  await expect.poll(async () => (await app.control()).shortcuts).toEqual(["⇧⌘6", "⌥⇧R"]);
});

test("Esc とほかの場所のクリックで、キーの入力をやめる", async ({ page, app }) => {
  for (const leave of [
    () => page.keyboard.press("Escape"),
    () => popup(page, "動画の形式").focus(),
  ]) {
    await shortcut(page).click();
    await expect(shortcut(page)).toHaveText("キーを押してください");
    await leave();
    await expect(shortcut(page)).toHaveText("⇧⌘6");
    await expect.poll(async () => (await app.control()).shortcuts).toEqual(["⇧⌘6", "⇧⌘7"]);
  }
});

test("使えないキーは理由を出し、前のキーが効いたままになる", async ({ page, app }) => {
  await app.control({ taken: "⌥⇧R" });
  for (const [press, shown, reason] of [
    ["Alt+Shift+KeyR", "⌥⇧R", "macOS に登録できないキーです。\n今は ⇧⌘6 のままです"],
    ["Meta+Shift+Digit5", "⇧⌘5", "macOS の録画が使っているキーです。\n今は ⇧⌘6 のままです"],
    ["Meta+Shift+Digit7", "⇧⌘7", "もう片方のショートカットと同じキーです。\n今は ⇧⌘6 のままです"],
    ["KeyA", "A", "⇧⌘ や ⌥⌘ のように、2つ以上と組み合わせてください。\n今は ⇧⌘6 のままです"],
  ] as const) {
    await shortcut(page).click();
    await page.keyboard.press(press);
    await expect(shortcut(page)).toHaveText(shown);
    await expect(page.getByRole("alert")).toHaveText(reason, { useInnerText: true });
    expect((await app.control()).shortcuts).toEqual(["⇧⌘6", "⇧⌘7"]);
  }
  // 別の設定を変えたら、済んだ話は消える。
  await popup(page, "動画の形式").selectOption("gif");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(shortcut(page)).toHaveText("⇧⌘6");
});

test("起動したときに使えなかったショートカットを知らせる", async ({ page, app }) => {
  await app.control({ taken: "⇧⌘6" });
  await shortcut(page).click();
  await page.keyboard.press("Escape");

  await expect(page.getByText("macOS に登録できていません")).toBeVisible();
});

test("ログイン時に開く設定は、macOS に断られたら元に戻る", async ({ page, app }) => {
  const box = page.getByRole("checkbox", { name: "ログイン時に開く" });
  await box.click();
  await expect(box).toBeChecked();
  await app.control({ refusesLogin: true });
  await box.click();
  await expect(page.getByRole("alert")).toContainText("ログイン項目");
  await expect(box).toBeChecked();
});

test("キーを待ったまま窓が閉じても、ショートカットは戻る", async ({ page, app }) => {
  await shortcut(page).click();
  await expect.poll(async () => (await app.control()).shortcuts).toEqual([]);
  await page.reload();

  await expect(shortcut(page)).toHaveText("⇧⌘6");
  expect((await app.control()).shortcuts).toEqual(["⇧⌘6", "⇧⌘7"]);
});

test("フォルダを選んでいる間も、ほかの設定を変えられる", async ({ page }) => {
  const answer = Promise.withResolvers<void>();
  await page.route("**/call", async (route) => {
    if (route.request().postData()?.includes("pick-folder")) await answer.promise;
    await route.continue();
  });
  await popup(page, "保存先").selectOption("pick");
  await popup(page, "動画の形式").selectOption("gif");

  await expect(popup(page, "動画の形式")).toHaveValue("gif");
  answer.resolve();
});

test("返事を待つ間に押し直した項目は、最後に押したとおりになる", async ({ page, app }) => {
  await page.route("**/call", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 150));
    await route.continue();
  });
  const login = page.getByRole("checkbox");
  await login.click();
  await expect(login).toBeChecked();
  await login.click();

  await expect(login).not.toBeChecked();
  await expect.poll(async () => (await app.control()).opensAtLogin).toBe(false);
  await expect(login).not.toBeChecked();
});

test("先に変えた設定が断られたことは、続けて別の設定を変えても分かる", async ({ page, app }) => {
  await app.control({ refusesLogin: true });
  await page.route("**/call", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 150));
    await route.continue();
  });
  await page.getByRole("checkbox").click();
  await popup(page, "動画の形式").selectOption("gif");

  await expect(popup(page, "動画の形式")).toHaveValue("gif");
  await expect(page.getByRole("alert")).toContainText("ログイン項目");
});
