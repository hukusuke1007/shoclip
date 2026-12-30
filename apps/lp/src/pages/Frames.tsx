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
  name: string;
  /** 秒 */
  length: number;
  Film: ComponentType<{ t: number }>;
}

/** README に載せる絵 */
export const REELS: Reel[] = [
  { name: "story", length: STORY.length, Film: Story },
  { name: "paste", length: PASTE.length, Film: Paste },
  { name: "ask", length: ASK.length, Film: Ask },
  { name: "proof", length: PROOF.length, Film: Proof },
];

/** 時刻 `t` の絵 */
export const renderFrame = (locale: Locale, { Film }: Reel, t: number) =>
  renderToStaticMarkup(
    <TextsProvider value={textsOf(locale)}>
      <CopyProvider value={COPIES[locale]}>
        <Stage>
          <Film t={t} />
        </Stage>
      </CopyProvider>
    </TextsProvider>,
  );
