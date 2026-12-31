import { ASK, Ask } from "@app/tutorial/stage/Ask";
import { type Texts, TextsProvider } from "@app/texts";
import { type Copy, CopyProvider, Lines, useCopy } from "../copy";
import { Both, BOTH } from "../films/Both";
import { Paste, PASTE } from "../films/Paste";
import { Proof, PROOF } from "../films/Proof";
import type { Locale } from "../locales";
import { useOs } from "../os";
import { AgentIcons, Register } from "./agents";
import { Command } from "./Command";
import { Downloads } from "./Downloads";
import { Film } from "./Film";
import { Footer } from "./Footer";
import { Header } from "./Header";
import { Last } from "./Last";
import { Row } from "./Row";
import { Short } from "./Short";

export interface HomeProps {
  locale: Locale;
  copy: Copy;
  texts: Texts;
}

const ASKED = { length: ASK.length, still: ASK.cuts[0].still };

/** トップページ */
export const Home = ({ locale, copy, texts }: HomeProps) => (
  <TextsProvider value={texts}>
    <CopyProvider value={copy}>
      <Header locale={locale} />
      <main>
        <div className="hero">
          <h1>
            <Lines>{copy.h1}</Lines>
          </h1>
          <div className="lead">
            <p>{copy.lead}</p>
            <Downloads />
          </div>
        </div>
        <Film />
        <AgentIcons />
        <Row title={copy.paste} text={<PasteText />}>
          <Short film={PASTE}>{(t) => <Paste t={t} />}</Short>
        </Row>
        <Row title={copy.shoot} text={copy.shootText}>
          <Short film={ASKED}>{(t) => <Ask t={t} />}</Short>
          <Register />
        </Row>
        <Row title={copy.test} text={copy.testText}>
          <Short film={PROOF}>{(t) => <Proof t={t} />}</Short>
          <Record />
        </Row>
        <Row title={copy.both} text={copy.bothText}>
          <Short film={BOTH}>{(t) => <Both t={t} />}</Short>
        </Row>
        <Row title={copy.faq}>
          <h3>{copy.q1}</h3>
          <p>{copy.a1}</p>
          <p>{copy.a1Agents}</p>
          <h3>{copy.q2}</h3>
          <p>{copy.a2}</p>
          <h3>{copy.q3}</h3>
          <p>{copy.a3}</p>
        </Row>
        <Last />
      </main>
      <Footer locale={locale} />
    </CopyProvider>
  </TextsProvider>
);

const Record = () => (
  <Command>{`shoclip record ${useOs().target} -o after.mp4 -- pnpm test:e2e`}</Command>
);

/** 渡し方の文。`{image}` などを、見ている人の OS のキーに置き換える。 */
function PasteText() {
  const { pasteText } = useCopy();
  const { image, video, paste } = useOs();
  return pasteText.replace("{image}", image).replace("{video}", video).replace("{paste}", paste);
}
