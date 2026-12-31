import { textsOf } from "@app/languages";
import { TextsProvider } from "@app/texts";
import { renderToStaticMarkup } from "react-dom/server";
import { COPIES } from "../copies";
import { CopyProvider, Lines } from "../copy";
import { STORY, Story } from "../films/Story";
import type { Locale } from "../locales";
import { Name } from "../parts/Name";
import { Stage } from "../parts/Stage";

/** エージェントが撮って確かめたところ。続きの答えは、画像の下の端で切れるので、出る前にする。 */
const TIME = STORY.cuts[2].still - 1;

/** SNS でリンクを貼ったときに出る画像の HTML。`origin` は、画像と CSS を読む開発用サーバー。 */
export const renderShare = (locale: Locale, origin: string) =>
  `<!doctype html>${renderToStaticMarkup(
    <html lang={locale}>
      <head>
        <meta charSet="utf-8" />
        <base href={origin} />
        <link rel="stylesheet" href="/style/share.css" />
      </head>
      <body>
        <TextsProvider value={textsOf(locale)}>
          <CopyProvider value={COPIES[locale]}>
            <h1>
              <Lines>{COPIES[locale].h1}</Lines>
            </h1>
            <Name />
            <Stage view={STORY.view}>
              <Story t={TIME} />
            </Stage>
          </CopyProvider>
        </TextsProvider>
      </body>
    </html>,
  )}`;
