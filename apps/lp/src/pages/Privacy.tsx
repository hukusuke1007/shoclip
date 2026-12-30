import { marked } from "marked";
import { policyOf, type PolicyLocale } from "../locales";
import { Plain } from "./Plain";
import english from "./privacy.en.md?raw";
import japanese from "./privacy.ja.md?raw";

const DATE = "2026-12-31";
const VERSIONS = { en: policyOf("en"), ja: policyOf("ja") };
const TEXT = {
  en: {
    title: "Privacy policy",
    date: "Last updated December 31, 2026",
    description: "What the ShoClip app and website store and send.",
    body: english,
  },
  ja: {
    title: "プライバシーポリシー",
    date: "最終更新日 2026年12月31日",
    description: "ShoClip のアプリとウェブサイトが保存するもの、外部に送るものの説明です。",
    body: japanese,
  },
};

export function Privacy({ locale }: { locale: PolicyLocale }) {
  const { title, date, description, body } = TEXT[locale];
  return (
    <Plain locale={locale} title={title} description={description} versions={VERSIONS}>
      <p className="date">
        <time dateTime={DATE}>{date}</time>
      </p>
      <div dangerouslySetInnerHTML={{ __html: marked.parse(body, { async: false }) }} />
    </Plain>
  );
}
