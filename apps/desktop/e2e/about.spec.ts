import { expect, test } from "./app";

test.describe("一般", () => {
  test.use({ hash: "#general" });

  test("表示言語には、国旗を付ける", async ({ page }) => {
    const options = page.getByRole("combobox", { name: "表示言語" }).locator("option");
    await expect(options).toHaveText([
      "自動（OS設定）",
      "🇺🇸 English",
      "🇫🇷 Français",
      "🇧🇷 Português",
      "🇮🇹 Italiano",
      "🇪🇸 Español",
      "🇯🇵 日本語",
      "🇰🇷 한국어",
      "🇨🇳 简体中文",
      "🇹🇼 繁體中文",
    ]);
  });

  test("新しい版を確認して、入れ替える", async ({ page, app }) => {
    const update = page.getByRole("region", { name: "アップデート" });
    await expect(update.getByText("バージョン 0.1.0")).toBeVisible();
    await update.getByRole("button", { name: "今すぐ確認" }).click();
    await expect(update.getByRole("status")).toHaveText("最新です");

    await app.control({ offer: "0.2.0", isBusy: true });
    await update.getByRole("button", { name: "今すぐ確認" }).click();
    await expect(update.getByRole("status")).toHaveText("0.2.0 があります");
    await update.getByRole("button", { name: "更新して再起動" }).click();
    await expect(update.getByRole("alert")).toHaveText(
      "更新できませんでした\n録画の保存が終わってから、もう一度押してください",
      { useInnerText: true },
    );

    await app.control({ isBusy: false });
    await update.getByRole("button", { name: "更新して再起動" }).click();
    await expect(update.getByRole("button", { name: "更新しています…" })).toBeDisabled();
    await expect(update.getByRole("alert")).toHaveCount(0);
    const { installed, reopened } = await app.control();
    expect({ installed, reopened }).toEqual({ installed: ["0.2.0"], reopened: 1 });
  });

  test("配布元につながらなければ、そう伝える", async ({ page, app }) => {
    await app.control({ isOffline: true });
    await page.getByRole("button", { name: "今すぐ確認" }).click();
    await expect(page.getByRole("alert")).toHaveText("新しいバージョンを確認できませんでした");
  });

  test("自動の確認をやめると、開き直しても残る", async ({ page }) => {
    const auto = page.getByRole("checkbox", { name: "新しいバージョンを自動で確認" });
    await expect(auto).toBeChecked();
    await auto.click();
    await expect(auto).not.toBeChecked();
    await page.reload();
    await expect(auto).not.toBeChecked();
  });
});

test.describe("エージェント", () => {
  test.use({ hash: "#agents" });

  test("エージェントに許可すると、登録用のコマンドをコピーできる", async ({ page, app }) => {
    const agents = page.getByRole("region", { name: "MCP" });
    const allow = agents.getByRole("checkbox", { name: "MCP での撮影を許可" });
    await expect(allow).not.toBeChecked();
    await expect(agents.getByRole("button")).toHaveCount(0);
    await allow.click();
    await expect.poll(async () => (await app.control()).servesAgents).toBe(true);

    for (const [name, add] of [
      ["Claude Code", "claude mcp add --scope user"],
      ["Codex", "codex mcp add"],
      ["agy", "agy mcp add"],
      ["OpenCode", "opencode mcp add --global"],
      ["Grok", "grok mcp add"],
    ] as const) {
      await agents.getByRole("combobox", { name: "登録用のコマンド" }).selectOption(name);
      await expect(agents.getByRole("status")).toHaveCount(0);
      const command = `${add} shoclip -- '/Applications/ShoClip.app/Contents/MacOS/shoclip' mcp`;
      await expect(agents.getByText(command)).toBeVisible();
      await agents.getByRole("button", { name: "コピー" }).click();
      await expect(agents.getByRole("status")).toBeVisible();
      await expect.poll(async () => (await app.control()).copied).toBe(command);
    }

    await page.reload();
    await allow.click();
    await expect(allow).not.toBeChecked();
    expect((await app.control()).servesAgents).toBe(false);
  });
});

test.describe("アプリについて", () => {
  test.use({ hash: "#about" });

  test("版とリンクを出す", async ({ page, app }) => {
    await expect(page.getByText("バージョン 0.1.0")).toBeVisible();
    for (const name of ["GitHub", "開発者の X @hobbydevelop", "ライセンス MIT"]) {
      await page.getByRole("button", { name }).click();
    }
    await expect
      .poll(async () => (await app.control()).opened)
      .toEqual([
        "https://github.com/hukusuke1007/shoclip",
        "https://x.com/hobbydevelop",
        "https://github.com/hukusuke1007/shoclip/blob/main/LICENSE",
      ]);
  });

  test("使っているライブラリの、ライセンスの本文を読める", async ({ page }) => {
    await page.getByText("使用しているライブラリ").click();
    const list = page.getByRole("list", { name: "使用しているライブラリ" });
    await list.getByText(/^react \d/).click();
    await expect(list.getByText("Permission is hereby granted")).toBeVisible();
  });

  test("アプリのメニューから、ほかの設定に移れる", async ({ page }) => {
    await page.evaluate(() => (location.hash = "general"));
    await expect(page.getByRole("radio", { name: "一般" })).toBeChecked();
  });
});
