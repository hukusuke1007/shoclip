import en from "../../../locales/linux/en.json";
import es from "../../../locales/linux/es.json";
import fr from "../../../locales/linux/fr.json";
import it from "../../../locales/linux/it.json";
import ja from "../../../locales/linux/ja.json";
import ko from "../../../locales/linux/ko.json";
import pt from "../../../locales/linux/pt.json";
import zhHans from "../../../locales/linux/zh-Hans.json";
import zhHant from "../../../locales/linux/zh-Hant.json";
import type { Language } from "./languages";
import type { Texts } from "./texts";

const ALL = { en, fr, pt, it, es, ja, ko, "zh-Hans": zhHans, "zh-Hant": zhHant };

/** Linux だけの文に替える。 */
export function linuxTexts(texts: Texts, language: Language): Texts {
  const own = ALL[language];
  return {
    ...texts,
    folders: { ...texts.folders, ...own.folders },
    menu: { ...texts.menu, ...own.menu },
    screen: { ...texts.screen, ...own.screen },
    notice: { ...texts.notice, ...own.notice },
    trouble: { ...texts.trouble, ...own.trouble },
    settings: { ...texts.settings, ...own.settings },
    refusal: { ...texts.refusal, ...own.refusal },
    permission: { ...texts.permission, ...own.permission },
  };
}
