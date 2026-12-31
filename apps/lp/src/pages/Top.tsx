import { textsOf } from "@app/languages";
import { renderToString } from "react-dom/server";
import { COPIES } from "../copies";
import { homeOf, LOCALES, type Locale } from "../locales";
import { Home } from "../parts/Home";
import { DOWNLOADS, LICENSE, ORIGIN, REPOSITORY } from "../site";
import { Data, Page } from "./Page";

const VERSIONS = Object.fromEntries(LOCALES.map((locale) => [locale, homeOf(locale)]));

/** トップページ。同じ部品を、ブラウザーでも動かす（src/main.tsx）。 */
export function Top({ locale }: { locale: Locale }) {
  const data = { locale, copy: COPIES[locale], texts: textsOf(locale) };
  const { tagline, about, note, noteLinux } = data.copy;
  const description = `${about} ${note} / ${noteLinux}`;
  const app = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "ShoClip",
    description,
    url: ORIGIN + homeOf(locale),
    sameAs: REPOSITORY,
    image: `${ORIGIN}/icon.png`,
    applicationCategory: "DeveloperApplication",
    operatingSystem: "macOS 14 or later, Ubuntu 26.04 or later",
    processorRequirements: "Apple silicon on Mac, x64 or arm64 on Linux",
    downloadUrl: DOWNLOADS.mac,
    license: LICENSE,
    offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
  };
  return (
    <Page
      locale={locale}
      title={`ShoClip | ${tagline}`}
      description={description}
      path={homeOf(locale)}
      versions={VERSIONS}
      about={app}
    >
      <div id="root" dangerouslySetInnerHTML={{ __html: renderToString(<Home {...data} />) }} />
      <Data id="data" type="application/json" value={data} />
    </Page>
  );
}
