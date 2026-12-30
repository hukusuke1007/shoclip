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

  const program = "shoclip -- '/Applications/ShoClip.app/Contents/MacOS/shoclip' mcp";

  test("登録用のコマンドを、エージェントと登録先ごとにコピーできる", async ({ page, app }) => {
    const user = page.getByRole("radio", { name: "全体", exact: true });
    const project = page.getByRole("radio", { name: "プロジェクト", exact: true });
    for (const [name, everywhere, one] of [
      ["Claude Code", "claude mcp add --scope user", "claude mcp add --scope project"],
      ["Codex", "codex mcp add", null],
      ["agy", "agy mcp add", null],
      ["OpenCode", "opencode mcp add --global", "opencode mcp add"],
      ["Grok", "grok mcp add --scope user", "grok mcp add --scope project"],
    ] as const) {
      await page.getByRole("radio", { name, exact: true }).check();
      if (one === null) {
        // 前に選んだ「プロジェクト」は使えないので、全体に登録する。
        await expect(project).toBeDisabled();
        await expect(user).toBeChecked();
      }
      for (const [scope, add] of [
        [user, everywhere],
        [project, one],
      ] as const) {
        if (add === null) continue;
        await scope.check();
        await expect(page.getByText(`${add} ${program}`, { exact: true })).toBeVisible();
        await page.getByRole("button", { name: "コピー", exact: true }).click();
        await expect(page.getByRole("button", { name: "コピー済み" })).toBeVisible();
        await expect.poll(async () => (await app.control()).copied).toBe(`${add} ${program}`);
      }
    }
  });

  test("エージェントと登録先を替えても、箱の大きさと登録先の場所は変わらない", async ({ page }) => {
    const places = (parts: string) =>
      page.getByRole("region", { name: "登録" }).evaluate(
        (section, selector) =>
          [...section.querySelectorAll(selector)].map((one) => {
            const { x, y, width, height } = one.getBoundingClientRect();
            return [x, y, width, height].map(Math.round).join(" ");
          }),
        parts,
      );
    const [frame, all] = [".group, .segments, .segments label", "label, .command, .mark"];
    const first = await places(frame);
    for (const name of ["Codex", "agy", "OpenCode", "Grok", "Claude Code"]) {
      await page.getByRole("radio", { name, exact: true }).check();
      expect(await places(frame)).toEqual(first);
    }
    const before = await places(all);
    await page.getByRole("radio", { name: "プロジェクト", exact: true }).check();
    expect(await places(all)).toEqual(before);
  });

  test("エージェントは、キーでも選べる", async ({ page }) => {
    await page.getByRole("radio", { name: "Claude Code" }).focus();
    await page.keyboard.press("ArrowDown");
    await expect(page.getByText("codex mcp add")).toBeVisible();
    await expect(page.getByRole("button", { name: "ターミナルで実行" })).toHaveCount(1);
  });

  test("登録用のコマンドを、ターミナルで実行できる", async ({ page, app }) => {
    await page.getByRole("button", { name: "ターミナルで実行" }).click();
    await expect.poll(async () => (await app.control()).ran.length).toBe(1);

    await app.control({ picked: "clips" });
    await page.getByRole("radio", { name: "プロジェクト", exact: true }).check();
    await page.getByRole("button", { name: "フォルダを選んで実行…" }).click();
    await expect.poll(async () => (await app.control()).ran.length).toBe(2);
    expect((await app.control()).ran[1]).toMatch(/^cd '.*\/clips' /);

    await app.control({ refusesTerminal: true });
    await page.getByRole("button", { name: "フォルダを選んで実行…" }).click();
    await expect(page.getByRole("alert")).toHaveText("ターミナルを開けませんでした");
  });

  test("許可を切ると受付をやめ、コマンドを片付ける", async ({ page, app }) => {
    const allow = page.getByRole("checkbox", { name: "MCP での撮影を許可" });
    await expect(allow).toBeChecked();
    await allow.click();
    await expect(allow).not.toBeChecked();
    await expect(page.getByRole("button")).toHaveCount(0);
    await page.reload();
    await expect(allow).not.toBeChecked();
    await allow.click();
    await expect.poll(async () => (await app.control()).servesAgents).toBe(true);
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
