import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./app";

const part = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const popup = (page: Page | Locator, name: string) =>
  page.getByRole("combobox", { name, exact: true });
const format = (page: Page) => popup(part(page, "動画"), "形式");
const imageFormat = (page: Page) => popup(part(page, "画像"), "形式");
const folder = (page: Page) => popup(part(page, "動画"), "保存先");
const imageFolder = (page: Page) => popup(part(page, "画像"), "保存先");
const pickFolder = (page: Page, name: string) =>
  part(page, name).getByRole("button", { name: "フォルダを選ぶ…" });
const open = (page: Page, name: string) => page.getByRole("radio", { name, exact: true }).check();
const shortcut = (page: Page) =>
  part(page, "動画").getByRole("button", { name: /^ショートカット/ });
const imageShortcut = (page: Page) =>
  part(page, "画像").getByRole("button", { name: /^ショートカット/ });

test("初めの設定は、PNG、MP4、30 fps、デスクトップ、⇧⌘1 と ⇧⌘2", async ({ page }) => {
  await expect(imageFormat(page)).toHaveValue("png");
  await expect(format(page)).toHaveValue("mp4");
  await expect(popup(page, "フレームレート")).toHaveValue("30");
  await expect(imageFolder(page)).toHaveValue("desktop");
  await expect(folder(page)).toHaveValue("desktop");
  await expect(shortcut(page)).toHaveText("⇧⌘2");
  await expect(imageShortcut(page)).toHaveText("⇧⌘1");
  await open(page, "一般");
  const basics = part(page, "言語と起動");
  await expect(popup(basics, "表示言語")).toHaveValue("auto");
  await expect(basics.getByRole("checkbox", { name: "ログイン時に開く" })).not.toBeChecked();
});

test("左の一覧は、マウスを載せると色が変わり、選んでいるものとは違う色になる", async ({ page }) => {
  const color = (name: string) =>
    page
      .locator("label", { has: page.getByRole("radio", { name, exact: true }) })
      .evaluate((label) => getComputedStyle(label).backgroundColor);
  const [plain, chosen] = [await color("一般"), await color("撮影")];
  await page.getByRole("radio", { name: "一般", exact: true }).hover();
  expect(new Set([plain, chosen, await color("一般")]).size).toBe(3);
  await page.getByRole("radio", { name: "撮影", exact: true }).hover();
  expect(await color("撮影")).toBe(chosen);
});

test("Preview のものをゴミ箱に入れるキーと、保存の音を変えられる", async ({ page, app }) => {
  const trash = part(page, "プレビュー").getByRole("button", { name: /^ゴミ箱に入れる/ });
  await expect(trash).toHaveText("⇧⌘⌫");
  await trash.click();
  await page.keyboard.press("Control+Meta+KeyX");
  await expect(trash).toHaveText("⌃⌘X");
  expect((await app.control()).shortcuts).toEqual(["⇧⌘2", "⇧⌘1", "⌃⌘X"]);

  const sound = part(page, "画像").getByRole("checkbox", { name: "保存したら音を鳴らす" });
  await expect(sound).toBeChecked();
  await sound.click();
  await expect(sound).not.toBeChecked();
  const recordSound = part(page, "動画").getByRole("checkbox", { name: "開始と保存で音を鳴らす" });
  await expect(recordSound).toBeChecked();
  await recordSound.click();
  await expect(recordSound).not.toBeChecked();
  await page.reload();
  await expect(sound).not.toBeChecked();
  await expect(recordSound).not.toBeChecked();
  await expect(trash).toHaveText("⌃⌘X");
});

test("形式を変えると選べるフレームレートが変わり、開き直しても残る", async ({ page }) => {
  await popup(page, "フレームレート").selectOption("60");
  await expect(popup(page, "フレームレート")).toHaveValue("60");
  await format(page).selectOption("gif");
  await expect(popup(page, "フレームレート").locator("option")).toHaveText(["10 fps", "20 fps"]);
  await popup(page, "フレームレート").selectOption("10");
  await expect(popup(page, "フレームレート")).toHaveValue("10");

  await page.reload();
  await expect(format(page)).toHaveValue("gif");
  await expect(popup(page, "フレームレート")).toHaveValue("10");
  await format(page).selectOption("mp4");
  await expect(popup(page, "フレームレート")).toHaveValue("60");
});

test("長さの上限は、形式ごとに選べて、開き直しても残る", async ({ page }) => {
  const length = popup(page, "長さの上限");
  const chosen = length.locator("option:checked");
  await expect(chosen).toHaveText("制限なし");
  await length.selectOption("30分");
  await expect(chosen).toHaveText("30分");
  await format(page).selectOption("gif");
  await expect(length.locator("option")).toHaveText(["1分", "3分", "5分", "10分"]);
  await expect(chosen).toHaveText("1分");
  await length.selectOption("5分");
  await expect(chosen).toHaveText("5分");

  await page.reload();
  await expect(chosen).toHaveText("5分");
  await format(page).selectOption("mp4");
  await expect(chosen).toHaveText("30分");
  await length.selectOption("制限なし");
  await expect(chosen).toHaveText("制限なし");
});

test("プレビューを自動で閉じるまでの時間を選べて、閉じないようにもできる", async ({ page }) => {
  const closing = popup(part(page, "プレビュー"), "自動で閉じる");
  const chosen = closing.locator("option:checked");
  await expect(closing.locator("option")).toHaveText([
    "5秒後",
    "10秒後",
    "20秒後",
    "30秒後",
    "60秒後",
    "しない",
  ]);
  await expect(chosen).toHaveText("10秒後");
  await closing.selectOption("60秒後");
  await expect(chosen).toHaveText("60秒後");
  await closing.selectOption("しない");
  await expect(chosen).toHaveText("しない");

  await page.reload();
  await expect(chosen).toHaveText("しない");
});

test("保存先に、ほかのフォルダを選べる", async ({ page, app }) => {
  // 取り消したら、変わらない。
  await folder(page).selectOption("pick");
  await expect(folder(page)).toHaveValue("desktop");

  await app.control({ picked: "clips" });
  await folder(page).selectOption("pick");
  await expect(folder(page).locator("option:checked")).toHaveText(/\/clips$/);
  await folder(page).selectOption("movies");
  await expect(folder(page)).toHaveValue("movies");
});

test("保存先は、横のフォルダのボタンからも選べる", async ({ page, app }) => {
  await app.control({ picked: "clips" });
  await pickFolder(page, "画像").click();
  await expect(imageFolder(page).locator("option:checked")).toHaveText(/\/clips$/);
  await expect(folder(page)).toHaveValue("desktop");
  // 一時フォルダのパスは長い。項目の名前を押しのけず、先頭を省く。
  const place = await part(page, "画像").locator(".place").boundingBox();
  expect(place?.width).toBeLessThanOrEqual(220);

  await pickFolder(page, "動画").click();
  await expect(folder(page).locator("option:checked")).toHaveText(/\/clips$/);
});

test("画像と動画の保存先は、別々に変わり、開き直しても残る", async ({ page, app }) => {
  await app.control({ picked: "clips" });
  await imageFolder(page).selectOption("pick");
  await expect(imageFolder(page).locator("option:checked")).toHaveText(/\/clips$/);
  await expect(folder(page)).toHaveValue("desktop");
  await folder(page).selectOption("downloads");
  await expect(folder(page)).toHaveValue("downloads");
  await page.reload();

  await expect(imageFolder(page).locator("option:checked")).toHaveText(/\/clips$/);
  await expect(folder(page)).toHaveValue("downloads");
});

test("ショートカットは、押したキーに変わる", async ({ page, app }) => {
  await shortcut(page).click();
  await expect(shortcut(page)).toHaveText("キーを押してください");
  // 待つ間に今のキーを押しても、録画を始めない。
  await expect.poll(async () => (await app.control()).shortcuts).toEqual([]);

  await page.keyboard.press("Alt+Shift+KeyR");
  await expect(shortcut(page)).toHaveText("⌥⇧R");
  expect((await app.control()).shortcuts).toEqual(["⌥⇧R", "⇧⌘1", "⇧⌘⌫"]);
});

test("画像のショートカットは、録画のものと別に変わる", async ({ page, app }) => {
  await imageShortcut(page).click();
  // 待つ間は、もう片方のキーも効かない。
  await expect.poll(async () => (await app.control()).shortcuts).toEqual([]);
  await page.keyboard.press("Meta+Shift+Digit2");
  await expect(page.getByRole("alert")).toHaveText(
    "ほかのショートカットと同じキーです。\n今は ⇧⌘1 のままです",
    { useInnerText: true },
  );
  await expect(shortcut(page)).toHaveText("⇧⌘2");

  await imageShortcut(page).click();
  await page.keyboard.press("Control+Alt+KeyS");
  await expect(imageShortcut(page)).toHaveText("⌃⌥S");
  await expect(shortcut(page)).toHaveText("⇧⌘2");
  expect((await app.control()).shortcuts).toEqual(["⇧⌘2", "⌃⌥S", "⇧⌘⌫"]);
});

test("変えたショートカットは、画像も動画も初めのキーに戻せる", async ({ page, app }) => {
  const reset = (title: string) =>
    part(page, title).getByRole("button", { name: "デフォルトに戻す" });
  // 変えていない間は出さない。
  await expect(reset("画像")).toHaveCount(0);
  await expect(reset("動画")).toHaveCount(0);

  await imageShortcut(page).click();
  await page.keyboard.press("Control+Alt+KeyS");
  await shortcut(page).click();
  await page.keyboard.press("Meta+Shift+Digit1");
  await expect(shortcut(page)).toHaveText("⇧⌘1");

  // 初めのキーを、もう片方が使っている。
  await reset("画像").click();
  await expect(page.getByRole("alert")).toHaveText(
    "ほかのショートカットと同じキーです。\n今は ⌃⌥S のままです",
    { useInnerText: true },
  );

  await reset("動画").click();
  await expect(shortcut(page)).toHaveText("⇧⌘2");
  await expect(reset("動画")).toHaveCount(0);
  await reset("画像").click();
  await expect(imageShortcut(page)).toHaveText("⇧⌘1");
  await expect(reset("画像")).toHaveCount(0);
  expect((await app.control()).shortcuts).toEqual(["⇧⌘2", "⇧⌘1", "⇧⌘⌫"]);
});

test("変えた直後の Esc で、初めのキーに戻る", async ({ page, app }) => {
  for (const [field, first] of [
    [shortcut(page), "⇧⌘2"],
    [imageShortcut(page), "⇧⌘1"],
  ] as const) {
    await field.click();
    await page.keyboard.press("Control+Alt+KeyS");
    await expect(field).toHaveText("⌃⌥S");
    await expect(page.getByRole("button", { name: "デフォルトに戻す" })).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(field).toHaveText(first);
  }
  // ほかの操作をした後の Esc では、戻さない。
  await shortcut(page).click();
  await page.keyboard.press("Control+Alt+KeyS");
  await expect(shortcut(page)).toHaveText("⌃⌥S");
  await format(page).focus();
  await page.keyboard.press("Escape");
  await expect(shortcut(page)).toHaveText("⌃⌥S");
  expect((await app.control()).shortcuts).toEqual(["⌃⌥S", "⇧⌘1", "⇧⌘⌫"]);
});

test("macOS が使うのをやめたら、⇧⌘4 を選べる", async ({ page, app }) => {
  const hint = page.getByText("⇧⌘4 は macOS が使用中");
  await expect(hint).toHaveCount(0);
  await imageShortcut(page).click();
  await expect(hint).toBeVisible();
  await part(page, "画像").getByRole("button", { name: "システム設定を開く" }).click();
  await expect.poll(async () => (await app.control()).opened).toEqual(["キーボードショートカット"]);

  await app.control({ freed: "⇧⌘4" });
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(imageShortcut(page)).toHaveText("⇧⌘1");
  await imageShortcut(page).click();
  await expect(hint).toHaveCount(0);
  await page.keyboard.press("Meta+Shift+Digit4");
  await expect(imageShortcut(page)).toHaveText("⇧⌘4");
  expect((await app.control()).shortcuts).toEqual(["⇧⌘2", "⇧⌘4", "⇧⌘⌫"]);
});

test("片方がキーを待つ間にもう片方を押すと、待つ方が移る", async ({ page, app }) => {
  await shortcut(page).click();
  await imageShortcut(page).click();
  await expect(shortcut(page)).toHaveText("⇧⌘2");
  await expect(imageShortcut(page)).toHaveText("キーを押してください");

  await page.keyboard.press("Alt+Shift+KeyR");
  await expect(imageShortcut(page)).toHaveText("⌥⇧R");
  await expect.poll(async () => (await app.control()).shortcuts).toEqual(["⇧⌘2", "⌥⇧R", "⇧⌘⌫"]);
});

test("Esc とほかの場所のクリックで、キーの入力をやめる", async ({ page, app }) => {
  for (const leave of [() => page.keyboard.press("Escape"), () => format(page).focus()]) {
    await shortcut(page).click();
    await expect(shortcut(page)).toHaveText("キーを押してください");
    await leave();
    await expect(shortcut(page)).toHaveText("⇧⌘2");
    await expect.poll(async () => (await app.control()).shortcuts).toEqual(["⇧⌘2", "⇧⌘1", "⇧⌘⌫"]);
  }
});

test("使えないキーは理由を出し、前のキーが効いたままになる", async ({ page, app }) => {
  await app.control({ taken: "⌥⇧R" });
  for (const [press, shown, reason] of [
    ["Alt+Shift+KeyR", "⌥⇧R", "macOS に登録できないキーです。\n今は ⇧⌘2 のままです"],
    [
      "Meta+Shift+Digit5",
      "⇧⌘5",
      "macOS のスクリーンショットが使っているキーです。\n今は ⇧⌘2 のままです",
    ],
    ["Meta+Shift+Digit1", "⇧⌘1", "ほかのショートカットと同じキーです。\n今は ⇧⌘2 のままです"],
    ["KeyA", "A", "⇧⌘ や ⌥⌘ のように、2つ以上と組み合わせてください。\n今は ⇧⌘2 のままです"],
  ] as const) {
    await shortcut(page).click();
    await page.keyboard.press(press);
    await expect(shortcut(page)).toHaveText(shown);
    await expect(page.getByRole("alert")).toHaveText(reason, { useInnerText: true });
    expect((await app.control()).shortcuts).toEqual(["⇧⌘2", "⇧⌘1", "⇧⌘⌫"]);
  }
  // 別の設定を変えたら、済んだ話は消える。
  await format(page).selectOption("gif");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(shortcut(page)).toHaveText("⇧⌘2");
});

test("起動したときに使えなかったショートカットを知らせる", async ({ page, app }) => {
  await app.control({ taken: "⇧⌘2" });
  await shortcut(page).click();
  await page.keyboard.press("Escape");

  await expect(page.getByText("macOS に登録できていません")).toBeVisible();
});

test("ログイン時に開く設定は、macOS に断られたら元に戻る", async ({ page, app }) => {
  await open(page, "一般");
  const box = page.getByRole("checkbox", { name: "ログイン時に開く" });
  await box.click();
  await expect.poll(async () => (await app.control()).opensAtLogin).toBe(true);
  await app.control({ refusesLogin: true });
  await box.click();
  await expect(page.getByRole("alert")).toContainText("ログイン項目");
  await expect(box).toBeChecked();
});

test("キーを待ったまま窓が閉じても、ショートカットは戻る", async ({ page, app }) => {
  await shortcut(page).click();
  await expect.poll(async () => (await app.control()).shortcuts).toEqual([]);
  await page.reload();

  await expect(shortcut(page)).toHaveText("⇧⌘2");
  expect((await app.control()).shortcuts).toEqual(["⇧⌘2", "⇧⌘1", "⇧⌘⌫"]);
});

test("フォルダを選んでいる間も、ほかの設定を変えられる", async ({ page }) => {
  const answer = Promise.withResolvers<void>();
  await page.route("**/call", async (route) => {
    if (route.request().postData()?.includes("pick-folder")) await answer.promise;
    await route.continue();
  });
  await folder(page).selectOption("pick");
  await format(page).selectOption("gif");

  await expect(format(page)).toHaveValue("gif");
  await expect(pickFolder(page, "動画")).toBeDisabled();
  answer.resolve();
  await expect(pickFolder(page, "動画")).toBeEnabled();
});

test("返事を待つ間に押し直した項目は、最後に押したとおりになる", async ({ page, app }) => {
  await page.route("**/call", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 150));
    await route.continue();
  });
  await open(page, "一般");
  const login = page.getByRole("checkbox", { name: "ログイン時に開く" });
  await login.click();
  await expect(login).toBeChecked();
  await login.click();

  await expect(login).not.toBeChecked();
  await expect.poll(async () => (await app.control()).opensAtLogin).toBe(false);
  await expect(login).not.toBeChecked();
});

test("先に変えた設定が断られたことは、続けて別の設定を変えても分かる", async ({ page, app }) => {
  await app.control({ refusesLogin: true });
  // 断られるのは、次の設定を変えた後にする。
  const answer = Promise.withResolvers<void>();
  await page.route("**/call", async (route) => {
    if (route.request().postData()?.includes("set-login")) await answer.promise;
    await route.continue();
  });
  await open(page, "一般");
  await page.getByRole("checkbox", { name: "ログイン時に開く" }).click();
  await open(page, "撮影");
  await format(page).selectOption("gif");
  answer.resolve();

  await expect(format(page)).toHaveValue("gif");
  await open(page, "一般");
  await expect(page.getByRole("alert")).toContainText("ログイン項目");
});

test("画像の形式は、動画の形式と別に変わり、開き直しても残る", async ({ page }) => {
  await imageFormat(page).selectOption("jpeg");
  await expect(imageFormat(page)).toHaveValue("jpeg");
  await page.reload();

  await expect(imageFormat(page)).toHaveValue("jpeg");
  await expect(format(page)).toHaveValue("mp4");
});

test("表示言語を変えると、その場で変わり、開き直しても残る", async ({ page }) => {
  await open(page, "一般");
  await popup(page, "表示言語").selectOption("fr");
  await expect(popup(page, "Langue")).toHaveValue("fr");
  await expect(page.locator("[lang=fr]").getByRole("main")).toBeVisible();
  await page.reload();

  await expect(popup(page, "Langue")).toHaveValue("fr");
  await open(page, "Capture");
  await expect(page.getByRole("heading")).toHaveText(["Capture", "Image", "Vidéo", "Aperçu"]);
  await open(page, "Général");
  await popup(page, "Langue").selectOption("auto");
  await open(page, "撮影");
  await expect(page.getByRole("heading")).toHaveText(["撮影", "画像", "動画", "プレビュー"]);
});

test("左の一覧は、キーでも切り替えられる", async ({ page }) => {
  await page.getByRole("radio", { name: "撮影" }).focus();
  await page.keyboard.press("ArrowDown");
  await expect(part(page, "登録")).toBeVisible();
  await expect(format(page)).toHaveCount(0);
  await page.keyboard.press("ArrowUp");

  await expect(format(page)).toBeVisible();
});

for (const language of ["en", "fr", "pt", "it", "es", "ja", "ko", "zh-Hans", "zh-Hant"]) {
  test(`高さは変わらず、文がはみ出さない（${language}）`, async ({ page }) => {
    await page.getByRole("radio").nth(2).check();
    await page.locator("#language").selectOption(language);
    await expect(page.locator(`div[lang=${language}]`)).toBeVisible();
    for (const at of [0, 1, 2, 3]) {
      await page.getByRole("radio").nth(at).check();
      // 「プロジェクト」のほうが、実行のボタンの文が長い。
      if (at === 1) await page.locator("[name=scope]").nth(1).check();
      const sizes = await page.getByRole("main").evaluate((main) => {
        const body = main.querySelector(".body");
        const boxes = [...main.querySelectorAll(".panes label, .title, .row, .popup > span")];
        const lines = [...main.querySelectorAll(".row > *")];
        return {
          height: main.getBoundingClientRect().height,
          scrolls: body !== null && body.scrollHeight > body.clientHeight,
          wide: boxes.filter((one) => one.scrollWidth > one.clientWidth).length,
          tall: lines.filter((one) => one.getBoundingClientRect().height > 24).length,
        };
      });
      const all = { language, at, height: 600, scrolls: false, wide: 0, tall: 0 };
      expect({ language, at, ...sizes }).toEqual(all);
    }
  });
}

test("窓を広げると、中身も広がる", async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 900 });
  const sizes = await page.getByRole("main").evaluate((main) => ({
    height: main.getBoundingClientRect().height,
    width: main.querySelector("section")?.getBoundingClientRect().width,
    scrolls: document.documentElement.scrollWidth > innerWidth,
  }));
  expect(sizes).toEqual({ height: 900, width: 640, scrolls: false });
});

test.describe("対応していない言語の Mac", () => {
  test.use({ language: "de-DE" });

  test("英語で出す", async ({ page }) => {
    await expect(page.getByRole("heading")).toHaveText(["Capture", "Image", "Video", "Preview"]);
    await open(page, "General");
    await expect(popup(page, "Language").locator("option:checked")).toHaveText(
      "Automatic (system)",
    );
  });
});
