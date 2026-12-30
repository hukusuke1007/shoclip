import { createContext, useContext } from "react";
import en from "../../../locales/en.json";
import es from "../../../locales/es.json";
import fr from "../../../locales/fr.json";
import it from "../../../locales/it.json";
import ja from "../../../locales/ja.json";
import ko from "../../../locales/ko.json";
import pt from "../../../locales/pt.json";
import zhHans from "../../../locales/zh-Hans.json";
import zhHant from "../../../locales/zh-Hant.json";

export type Texts = typeof en;

const ALL = { en, fr, pt, it, es, ja, ko, "zh-Hans": zhHans, "zh-Hant": zhHant };

export type Language = keyof typeof ALL;

/** 設定に並べる、国旗と、それぞれの言語での名前 */
export const LANGUAGES: { value: Language; text: string }[] = [
  { value: "en", text: "🇺🇸 English" },
  { value: "fr", text: "🇫🇷 Français" },
  { value: "pt", text: "🇧🇷 Português" },
  { value: "it", text: "🇮🇹 Italiano" },
  { value: "es", text: "🇪🇸 Español" },
  { value: "ja", text: "🇯🇵 日本語" },
  { value: "ko", text: "🇰🇷 한국어" },
  { value: "zh-Hans", text: "🇨🇳 简体中文" },
  { value: "zh-Hant", text: "🇹🇼 繁體中文" },
];

export const textsOf = (language: Language): Texts => ALL[language];

const TextsContext = createContext<Texts>(en);
export const TextsProvider = TextsContext.Provider;
export const useTexts = () => useContext(TextsContext);
