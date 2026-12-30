import { homeOf, LOCALES, type Locale } from "../src/locales";

interface Context {
  request: Request;
  next: () => Promise<Response>;
}

/** `Accept-Language` に書かれた言語を、希望の強い順に並べる。 */
const wanted = (header: string) =>
  header
    .split(",")
    .map((part) => {
      const [tag, weight] = part.toLowerCase().split(";q=");
      return { tag: tag.trim(), weight: Number(weight ?? 1) };
    })
    .filter(({ weight }) => weight > 0)
    .toSorted((a, b) => b.weight - a.weight);

/** 中国語は、字体の指定がなければ地域で決める。 */
function localeOf(tag: string): Locale | undefined {
  const [language, region] = tag.split("-");
  if (language !== "zh") return LOCALES.find((locale) => locale === language);
  return ["hant", "tw", "hk", "mo"].includes(region) ? "zh-Hant" : "zh-Hans";
}

/** 英語のトップページに来た人を、ブラウザーの言語のページに送る。検索のロボットは言語を伝えないので、英語のまま。 */
export function onRequestGet({ request, next }: Context): Response | Promise<Response> {
  const { origin, search } = new URL(request.url);
  // サイトの中から来た人は、英語を選んでいる。
  if (request.headers.get("Referer")?.startsWith(`${origin}/`)) return next();
  const languages = wanted(request.headers.get("Accept-Language") ?? "");
  const [locale = "en"] = languages.flatMap(({ tag }) => localeOf(tag) ?? []);
  if (locale === "en") return next();
  const headers = { Location: homeOf(locale) + search, "Cache-Control": "no-store" };
  return new Response(null, { status: 302, headers });
}
