import { textsOf } from "@app/languages";
import { TextsProvider } from "@app/texts";
import { ASK, Ask } from "@app/tutorial/stage/Ask";
import type { ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { COPIES } from "../copies";
import { CopyProvider } from "../copy";
import { Paste, PASTE } from "../films/Paste";
import { Proof, PROOF } from "../films/Proof";
import { STORY, Story } from "../films/Story";
import type { Locale } from "../locales";
import { Stage } from "../parts/Stage";

interface Reel {
  /** 秒 */
  length: number;
  /** 先頭の、幅の広い絵か */
  isWide?: boolean;
  Film: ComponentType<{ t: number }>;
}

/** README に載せる絵。名前は、画像のファイル名になる。 */
export const REELS: Record<string, Reel> = {
  story: { length: STORY.length, isWide: true, Film: Story },
  paste: { length: PASTE.length, Film: Paste },
  ask: { length: ASK.length, Film: Ask },
  proof: { length: PROOF.length, Film: Proof },
};

/** 時刻 `t` の絵 */
export function renderFrame(locale: Locale, name: string, t: number) {
  const { Film, isWide } = REELS[name];
  return renderToStaticMarkup(
    <TextsProvider value={textsOf(locale)}>
      <CopyProvider value={COPIES[locale]}>
        <Stage isWide={isWide}>
          <Film t={t} />
        </Stage>
      </CopyProvider>
    </TextsProvider>,
  );
}
