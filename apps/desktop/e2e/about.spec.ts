import type { Page } from "@playwright/test";
import { expect, test } from "./app";

/** 登録するエージェントの1行 */
const row = (page: Page, name: string) =>
  page.locator("details", { has: page.getByText(name, { exact: true }) });
const toggle = (page: Page, name: string) => row(page, name).locator("summary").click();
const scope = (page: Page, name: string) => page.getByRole("radio", { name, exact: true });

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
    await expect.poll(async () => (await app.control()).reopened).toBe(1);
    expect((await app.control()).installed).toEqual(["0.2.0"]);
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

  const path = "/Applications/ShoClip.app/Contents/MacOS/shoclip";
  const add = (command: string) => `${command} shoclip -- '${path}' mcp`;

  test("登録用のコマンドを、エージェントと登録先ごとにコピーできる", async ({ page, app }) => {
    for (const [name, everywhere, one] of [
      ["Codex", add("codex mcp add"), add("mkdir -p .codex; CODEX_HOME=.codex codex mcp add")],
      ["Claude Code", add("claude mcp add --scope user"), add("claude mcp add --scope project")],
      [
        "Antigravity",
        add("agy mcp add"),
        `mkdir -p .agents; [ -s .agents/mcp_config.json ] || echo '{"mcpServers":{}}' > .agents/mcp_config.json; ` +
          `plutil -replace mcpServers.shoclip -json '{"args":["mcp"],"command":"${path}"}' -r .agents/mcp_config.json`,
      ],
      ["Grok Build", add("grok mcp add --scope user"), add("grok mcp add --scope project")],
      ["OpenCode", add("opencode mcp add --global"), add("opencode mcp add")],
    ] as const) {
      const agent = row(page, name);
      if (name !== "Codex") await toggle(page, name);
      for (const [where, command] of [
        ["全体", everywhere],
        ["プロジェクト", one],
      ] as const) {
        await scope(page, where).check();
        await expect(agent.getByText(command, { exact: true })).toBeVisible();
        await agent.getByRole("button", { name: "コピー", exact: true }).click();
        // 前に写したものからは、「コピー済み」が消える。
        await expect(page.getByRole("button", { name: "コピー済み" })).toHaveCount(1);
        await expect(agent.getByRole("button", { name: "コピー済み" })).toBeVisible();
        await expect.poll(async () => (await app.control()).copied).toBe(command);
      }
    }
  });

  test("エージェントは、ほかを閉じずに開け閉めできる", async ({ page }) => {
    const opened = page.locator("details[open] > summary");
    await expect(opened).toHaveText(["Codex"]);
    await toggle(page, "Claude Code");
    await toggle(page, "OpenCode");
    await expect(opened).toHaveText(["Codex", "Claude Code", "OpenCode"]);
    await toggle(page, "Codex");
    await expect(opened).toHaveText(["Claude Code", "OpenCode"]);

    await row(page, "Antigravity").locator("summary").press("Enter");
    await expect(opened).toHaveText(["Claude Code", "Antigravity", "OpenCode"]);
    await scope(page, "プロジェクト").check();
    await expect(opened).toHaveText(["Claude Code", "Antigravity", "OpenCode"]);
  });

  test("開け閉めしても登録先を替えても、ほかの部品の幅と高さは変わらない", async ({ page }) => {
    const sizes = () =>
      page
        .getByRole("region", { name: "登録" })
        .locator(".segments, summary, details[open] .command")
        .evaluateAll((parts) =>
          parts.map((one) => {
            const { x, width, height } = one.getBoundingClientRect();
            // コマンドの高さは、長さに合わせて変わる。
            const kept = one.matches(".command") ? [x, width] : [x, width, height];
            return kept.map(Math.round).join(" ");
          }),
        );
    const lines = async () => [...new Set(await sizes())].toSorted();
    await expect(page.locator("details[open]")).toHaveCount(1);
    const first = await lines();
    for (const name of ["Claude Code", "Antigravity", "Grok Build", "OpenCode"])
      await toggle(page, name);
    expect(await lines()).toEqual(first);
    await scope(page, "プロジェクト").check();
    expect(await lines()).toEqual(first);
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
    const allow = page.getByRole("checkbox", { name: "MCP とコマンドでの撮影を許可" });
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
    for (const name of [
      "ShoClip の公式サイト",
      "GitHub",
      "開発者の X @hobbydevelop",
      "ライセンス MIT",
    ]) {
      await page.getByRole("button", { name }).click();
    }
    await expect
      .poll(async () => (await app.control()).opened)
      .toEqual([
        "https://shoclip.pages.dev",
        "https://github.com/hukusuke1007/shoclip",
        "https://x.com/hobbydevelop",
        "https://github.com/hukusuke1007/shoclip/blob/main/LICENSE",
      ]);
  });

  test("使い方を、いつでも開き直せる", async ({ page, app }) => {
    await page.getByRole("button", { name: "使い方" }).click();
    await expect.poll(async () => (await app.control()).showedTutorial).toBe(1);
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
