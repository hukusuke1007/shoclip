import { homeOf, type PolicyLocale } from "../locales";
import { Plain } from "./Plain";

const TEXT = {
  en: { title: "This page doesn’t exist", home: "Go to the home page" },
  ja: { title: "ページが見つかりません", home: "トップページへ" },
};

export function NotFound({ locale }: { locale: PolicyLocale }) {
  const { title, home } = TEXT[locale];
  return (
    <Plain locale={locale} title={title} description={title}>
      <a className="get" href={homeOf(locale)}>
        {home}
      </a>
    </Plain>
  );
}
