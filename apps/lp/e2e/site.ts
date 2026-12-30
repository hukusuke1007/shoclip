import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test as base, type BrowserContext, expect } from "@playwright/test";
import { ORIGIN } from "../src/site";

const DIST = join(import.meta.dirname, "../dist");

/** `/ja/privacy` のような URL の、dist の中のファイル。Cloudflare Pages と同じ決まりで探す。 */
export function fileOf(path: string) {
  const found = [path, `${path}.html`, `${path}index.html`].map((name) => join(DIST, name));
  return found.find((file) => /\.\w+$/.test(file) && existsSync(file));
}

/** `_headers` の `/*` に書いたヘッダー */
const HEADERS = Object.fromEntries(
  readFileSync(join(DIST, "_headers"), "utf8")
    .split("\n\n")[0]
    .split("\n")
    .slice(1)
    .map((line) => line.trim().split(/: (.*)/)),
);

const BEACON = "https://static.cloudflareinsights.com/beacon.min.js";

/** 公開したときと同じ URL で、dist を返す。外には出ない。 */
async function serve(context: BrowserContext) {
  await context.route("**", async (route) => {
    const { origin, pathname } = new URL(route.request().url());
    if (route.request().url() === BEACON) {
      await route.fulfill({ contentType: "text/javascript", body: "" });
      return;
    }
    const file = origin === ORIGIN ? fileOf(pathname) : undefined;
    if (!file) {
      await route.fulfill({ status: 404 });
      return;
    }
    await route.fulfill({ path: file, headers: HEADERS });
  });
}

/** 公開したときと同じ動きをするサイト。コンソールに誤りが出たら、テストを落とす。 */
export const test = base.extend({
  baseURL: ORIGIN,
  context: async ({ context }, use) => {
    await serve(context);
    const errors: string[] = [];
    context.on("console", (message) => {
      if (message.type() === "error") errors.push(message.text());
    });
    context.on("weberror", (error) => errors.push(error.error().message));
    await use(context);
    expect(errors).toEqual([]);
  },
});
export { expect };
