import { textsOf } from "@app/languages";
import { renderToString } from "react-dom/server";
import { COPIES } from "../copies";
import { homeOf, LOCALES, type Locale } from "../locales";
import { Home } from "../parts/Home";
import { DOWNLOADS, LICENSE, ORIGIN } from "../site";
import { Data, Page } from "./Page";

const VERSIONS = Object.fromEntries(LOCALES.map((locale) => [locale, homeOf(locale)]));

/** トップページ。同じ部品を、ブラウザーでも動かす（src/main.tsx）。 */
export function Top({ locale }: { locale: Locale }) {
  const data = { locale, copy: COPIES[locale], texts: textsOf(locale) };
  const { tagline, lead, note } = data.copy;
  const description = `${lead} ${note}`;
  const about = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "ShoClip",
    description,
    url: ORIGIN + homeOf(locale),
    image: `${ORIGIN}/icon.png`,
    applicationCategory: "DeveloperApplication",
    operatingSystem: DOWNLOADS.linux ? "macOS 14 or later, Linux" : "macOS 14 or later",
    processorRequirements: "Apple silicon",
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
      about={about}
    >
      <div id="root" dangerouslySetInnerHTML={{ __html: renderToString(<Home {...data} />) }} />
      <Data id="data" type="application/json" value={data} />
    </Page>
  );
}
