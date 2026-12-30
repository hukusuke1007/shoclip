import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { test as base, expect, type Page } from "@playwright/test";

const ROOT = fileURLToPath(new URL("../../../", import.meta.url));

/** 偽の OS で起きたこと */
interface Happened {
  /** 効いているショートカット。録画、画像の順 */
  shortcuts: string[];
  opensAtLogin: boolean;
  /** 窓の明るさ。`null` なら OS に合わせている */
  appearance: "light" | "dark" | null;
  asked: number;
  reopened: number;
  closed: number;
  /** 使い方の窓を、開いた回数と閉じた回数 */
  showedTutorial: number;
  closedTutorial: number;
  /** 入れ替えた版 */
  installed: string[];
  /** 開いたページ */
  opened: string[];
  /** エージェントからの頼みごとを受け付けているか */
  servesAgents: boolean;
  /** クリップボードの文字 */
  copied: string;
  /** ターミナルで実行したもの */
  ran: string[];
}

/** これから起きること */
interface Fate {
  picked?: string;
  taken?: string;
  /** macOS のスクリーンショットが使うのをやめたキー */
  freed?: string;
  refusesLogin?: boolean;
  refusesTerminal?: boolean;
  /** 配布元にある、新しい版 */
  offer?: string;
  isOffline?: boolean;
  isBusy?: boolean;
}

interface App {
  url: string;
  token: string;
  control: (fate?: Fate) => Promise<Happened>;
}

interface Fixtures {
  app: App;
  /** 開く窓。設定は空、許可は `#permission`、使い方は `#tutorial` */
  hash: string;
  /** OS の言語 */
  language: string;
  page: Page;
}

export const test = base.extend<Fixtures>({
  hash: ["", { option: true }],
  language: ["ja-JP", { option: true }],

  app: async ({ language }, use) => {
    const server = spawn(
      `${ROOT}target/debug/shoclip-e2e`,
      ["--dist", `${ROOT}apps/desktop/dist`, "--language", language],
      { stdio: ["pipe", "pipe", "inherit"] },
    );
    const line = await new Promise<string>((resolve, reject) => {
      createInterface(server.stdout).once("line", resolve);
      server.once("exit", () => reject(new Error("shoclip-e2e が起動しない")));
      server.once("error", reject);
    });
    const { url, token }: Pick<App, "url" | "token"> = JSON.parse(line);
    const control = async (fate: Fate = {}) => {
      const reply = await fetch(`${url}control`, {
        method: "POST",
        headers: { "x-token": token },
        body: JSON.stringify(fate),
      });
      const happened: Happened = await reply.json();
      return happened;
    };
    await use({ url, token, control });
    const ended = new Promise((resolve) => server.once("exit", resolve));
    server.stdin.end();
    await ended;
  },

  // Tauri の受け渡しだけを HTTP に置き換える。
  page: async ({ page, app, hash }, use) => {
    await page.addInitScript((token) => {
      const invoke = async (command: string, args: { request: object }) => {
        // 窓の大きさと場所は、本物のアプリだけで変わる。
        if (command !== "call") return null;
        const reply = await fetch("/call", {
          method: "POST",
          headers: { "x-token": token },
          body: JSON.stringify(args.request),
        });
        const result: { ok: unknown } | { error: unknown } = await reply.json();
        if ("error" in result) throw result.error;
        return result.ok;
      };
      Object.assign(window, { __TAURI_INTERNALS__: { invoke } });
    }, app.token);
    const problems: string[] = [];
    page.on("pageerror", (error) => problems.push(String(error)));
    page.on("console", (message) => {
      if (message.type() === "error") problems.push(message.text());
    });
    await page.goto(`${app.url}${hash}`);
    await use(page);
    expect(problems).toEqual([]);
  },
});

export { expect };
