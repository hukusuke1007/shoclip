import type { Copy } from "./copy";
import en from "./copy/en.json";
import es from "./copy/es.json";
import fr from "./copy/fr.json";
import it from "./copy/it.json";
import ja from "./copy/ja.json";
import ko from "./copy/ko.json";
import pt from "./copy/pt.json";
import zhHans from "./copy/zh-Hans.json";
import zhHant from "./copy/zh-Hant.json";
import type { Locale } from "./locales";

/** すべての言語の文。HTML を書き出すときだけに使い、ブラウザーには送らない。 */
export const COPIES: Record<Locale, Copy> = {
  en,
  fr,
  pt,
  it,
  es,
  ja,
  ko,
  "zh-Hans": zhHans,
  "zh-Hant": zhHant,
};
