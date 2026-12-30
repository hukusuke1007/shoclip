import type { ReactNode } from "react";
import { COPIES } from "../copies";
import { CopyProvider } from "../copy";
import { homeOf, type PolicyLocale } from "../locales";
import { Footer } from "../parts/Footer";
import { Name } from "../parts/Name";
import { Page } from "./Page";

/** 英語と日本語だけにあるページの、もう一方の言語 */
const OTHERS = {
  en: { locale: "ja", name: "日本語" },
  ja: { locale: "en", name: "English" },
} as const;

interface PlainProps {
  locale: PolicyLocale;
  title: string;
  description: string;
  /** 言語ごとの場所。検索に出さないページにはない */
  versions?: Record<PolicyLocale, string>;
  children: ReactNode;
}

/** 文だけのページ。JavaScript は使わない。 */
export function Plain({ locale, title, description, versions, children }: PlainProps) {
  const other = OTHERS[locale];
  return (
    <Page
      locale={locale}
      title={`${title} | ShoClip`}
      description={description}
      path={versions?.[locale]}
      versions={versions}
    >
      <CopyProvider value={COPIES[locale]}>
        <header>
          <a href={homeOf(locale)}>
            <Name />
          </a>
          {versions && (
            <a href={versions[other.locale]} hrefLang={other.locale} lang={other.locale}>
              {other.name}
            </a>
          )}
        </header>
        <main className="plain">
          <h1>{title}</h1>
          {children}
        </main>
        <Footer locale={locale} />
      </CopyProvider>
    </Page>
  );
}
