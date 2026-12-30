import { LOCALES } from "../../src/locales";
import { BUTTONS } from "../../src/site";

/** Cloudflare D1 のうち、ここで使うところ */
interface Database {
  prepare: (sql: string) => {
    bind: (...values: string[]) => { run: () => Promise<unknown> };
  };
}

interface Context {
  request: Request;
  env: { DB: Database };
}

/** 日付は日本時間で区切る。 */
const COUNT = `
  INSERT INTO downloads (day, button, page, count) VALUES (date('now', '+9 hours'), ?1, ?2, 1)
  ON CONFLICT (day, button, page) DO UPDATE SET count = count + 1`;

/** ダウンロードのボタンが押された回数を、日、ボタン、ページの言語ごとに数える。押した人の情報は残さない。 */
export async function onRequestPost({ request, env }: Context) {
  // ほかのサイトのページからは数えさせない。
  if (request.headers.get("Origin") !== new URL(request.url).origin) {
    return new Response(null, { status: 403 });
  }
  const [wantedButton, wantedPage] = (await request.text()).split(" ");
  const button = BUTTONS.find((one) => one === wantedButton);
  const page = LOCALES.find((one) => one === wantedPage);
  if (!button || !page) return new Response(null, { status: 400 });
  await env.DB.prepare(COUNT).bind(button, page).run();
  return new Response(null, { status: 204 });
}
