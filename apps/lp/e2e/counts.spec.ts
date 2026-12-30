import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { onRequestPost } from "../functions/api/download";
import { ANALYTICS_TOKEN, ORIGIN } from "../src/site";
import { expect, test } from "./site";

const TABLE = readFileSync(join(import.meta.dirname, "../migrations/0001_downloads.sql"), "utf8");

/** D1 の代わりに、同じ SQL を動かす SQLite */
function database() {
  const db = new DatabaseSync(":memory:");
  db.exec(TABLE);
  const DB = {
    prepare: (sql: string) => ({
      bind: (...values: string[]) => ({ run: async () => db.prepare(sql).run(...values) }),
    }),
  };
  const send = async (body: string, origin = ORIGIN) => {
    const headers = { Origin: origin };
    const request = new Request(`${ORIGIN}/api/download`, { method: "POST", headers, body });
    return (await onRequestPost({ request, env: { DB } })).status;
  };
  const counts = () =>
    db.prepare("SELECT button || ' ' || page || ' ' || count AS line FROM downloads").all();
  return { send, lines: () => counts().map(({ line }) => line) };
}

test("ダウンロードのボタンを押すと、ボタンの名前とページの言語だけを送る", async ({ page }) => {
  const sent: (string | null)[] = [];
  await page.route("/api/download", async (route) => {
    sent.push(route.request().postData());
    await route.fulfill({ status: 204 });
  });
  // 本物のダウンロードには進まない。
  await page.route("https://github.com/**", (route) => route.fulfill({ status: 204 }));
  await page.goto("/zh-hant/");
  await page.locator(".hero .get").first().click();
  await expect.poll(() => sent).toEqual(["mac-hero zh-Hant"]);
  await page.locator(".card .get").first().click();
  await expect.poll(() => sent).toEqual(["mac-hero zh-Hant", "mac-end zh-Hant"]);
  await page.locator(".card").getByRole("link", { name: "arm64" }).click();
  await expect.poll(() => sent.at(-1)).toBe("linux-end zh-Hant");
  await page.locator(".card .source").click();
  await page.waitForTimeout(200);
  expect(sent).toHaveLength(3);
});

test("押された回数を、ボタンと言語ごとに足す", async () => {
  const { send, lines } = database();
  expect(await send("mac-hero ja")).toBe(204);
  expect(await send("mac-hero ja")).toBe(204);
  expect(await send("linux-end zh-Hans")).toBe(204);
  expect(lines()).toEqual(["mac-hero ja 2", "linux-end zh-Hans 1"]);
});

test("決めた名前と言語のほかは残さず、ほかのサイトからは数えない", async () => {
  const { send, lines } = database();
  for (const body of ["", "mac-hero", "mac-hero de", "unknown ja", "ja mac-hero"]) {
    expect(await send(body), body).toBe(400);
  }
  expect(await send("mac-hero ja", "https://example.com")).toBe(403);
  expect(lines()).toEqual([]);
});

for (const path of ["/ja/", "/privacy"]) {
  test(`${path} の訪問を、計測の番号があるときだけ数える`, async ({ page }) => {
    await page.goto(path, { waitUntil: "networkidle" });
    const beacons = page.locator("script[data-cf-beacon]");
    await expect(beacons).toHaveCount(ANALYTICS_TOKEN ? 1 : 0);
  });
}
