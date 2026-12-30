import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { homeOf, LOCALES, POLICIES, policyOf } from "../locales";
import { ORIGIN } from "../site";
import { NotFound } from "./NotFound";
import { Privacy } from "./Privacy";
import { Top } from "./Top";

/** 鍵は URL */
const PAGES = new Map<string, () => ReactElement>([
  ...LOCALES.map((locale) => [homeOf(locale), () => <Top locale={locale} />] as const),
  ...POLICIES.map((locale) => [policyOf(locale), () => <Privacy locale={locale} />] as const),
  ["/404", () => <NotFound locale="en" />],
  ["/ja/404", () => <NotFound locale="ja" />],
]);

/** `path`（`/ja/index.html` など）のページを作る。`loads` は CSS と JavaScript の読み込みで、head の終わりに入れる。 */
export function render(path: string, loads: string) {
  const page = PAGES.get(path.replace(/(index)?\.html$/, ""));
  if (!page) throw new Error(`${path} の中身がない。src/pages/index.tsx に足す`);
  const html = renderToStaticMarkup(page());
  return `<!doctype html>${html.replace("</head>", () => `${loads.trim()}</head>`)}`;
}

/** 検索エンジンに渡すページの一覧。同じ内容のほかの言語も伝える。 */
export function sitemap(updated: string) {
  const groups = [
    LOCALES.map((locale) => ({ locale, url: ORIGIN + homeOf(locale) })),
    POLICIES.map((locale) => ({ locale, url: ORIGIN + policyOf(locale) })),
  ];
  const urls = groups.flatMap((group) => {
    const versions = group.map(
      ({ locale, url }) => `<xhtml:link rel="alternate" hreflang="${locale}" href="${url}"/>`,
    );
    return group.map(
      ({ url }) =>
        `<url><loc>${url}</loc><lastmod>${updated}</lastmod>\n${versions.join("\n")}\n</url>`,
    );
  });
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${urls.join("\n")}
</urlset>
`;
}
