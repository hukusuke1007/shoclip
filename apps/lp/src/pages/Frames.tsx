import { textsOf } from "@app/languages";
import { TextsProvider } from "@app/texts";
import type { ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { COPIES } from "../copies";
import { CopyProvider } from "../copy";
import { Paste, PASTE } from "../films/Paste";
import { Proof, PROOF } from "../films/Proof";
import type { View } from "../films/parts";
import { STORY, Story } from "../films/Story";
import type { Locale } from "../locales";
import { Stage } from "../parts/Stage";

interface Reel {
  /** 秒 */
  length: number;
  view: View;
  Film: ComponentType<{ t: number }>;
}

/** README に載せる絵。名前は、画像のファイル名になる。 */
export const REELS: Record<string, Reel> = {
  story: { ...STORY, Film: Story },
  paste: { ...PASTE, Film: Paste },
  proof: { ...PROOF, Film: Proof },
};

/** 時刻 `t` の絵 */
export function renderFrame(locale: Locale, name: string, t: number) {
  const { Film, view } = REELS[name];
  return renderToStaticMarkup(
    <TextsProvider value={textsOf(locale)}>
      <CopyProvider value={COPIES[locale]}>
        <Stage view={view}>
          <Film t={t} />
        </Stage>
      </CopyProvider>
    </TextsProvider>,
  );
}
