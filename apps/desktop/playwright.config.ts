import process from "node:process";
import { defineConfig, devices } from "@playwright/test";

const viewport = { width: 420, height: 320 };
const webkit = { name: "webkit", use: { ...devices["Desktop Safari"], viewport } };
const chrome = {
  name: "chrome",
  use: { ...devices["Desktop Chrome"], channel: "chrome", viewport },
};

// 偽の OS で動く shoclip-e2e を、テストごとに起動する。
export default defineConfig({
  testDir: "e2e",
  outputDir: "../../target/e2e",
  reporter: "list",
  // どのテストも専用のサーバーを使うので、同じファイルの中も同時に動かせる。
  fullyParallel: true,
  // 指定しないと CPU の数の半分になり、CI の macOS では1件ずつになる。
  workers: process.env.CI ? 2 : undefined,
  use: { locale: "ja-JP" },
  // 実際の画面は WebKit（WKWebView）で動く。Chrome では、WebKit だけの書き方に頼っていないかを見る。
  projects: [webkit, chrome],
});
