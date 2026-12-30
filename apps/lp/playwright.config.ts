import process from "node:process";
import { defineConfig, devices } from "@playwright/test";

// 書き出した dist を、公開したときと同じ URL とヘッダーで開く（e2e/site.ts）。サーバーは要らない。
export default defineConfig({
  testDir: "e2e",
  outputDir: "../../target/e2e-lp",
  reporter: "list",
  fullyParallel: true,
  workers: process.env.CI ? 2 : undefined,
  projects: [
    { name: "webkit", use: devices["Desktop Safari"] },
    { name: "chrome", use: { ...devices["Desktop Chrome"], channel: "chrome" } },
  ],
});
