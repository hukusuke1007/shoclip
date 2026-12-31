import { type Texts, TextsProvider } from "@app/texts";
import type { ReactNode } from "react";
import { type Copy, CopyProvider, Lines, useCopy } from "../copy";
import { Both, BOTH } from "../films/Both";
import { Paste, PASTE } from "../films/Paste";
import { Proof, PROOF } from "../films/Proof";
import type { Locale } from "../locales";
import { useOs } from "../os";
import { Register } from "./agents";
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
        <Row title={copy.shoot} text={copy.shootText} isLow>
          <Register />
        </Row>
        <Row title={copy.paste} text={<PasteText />}>
          <Short film={PASTE}>{(t) => <Paste t={t} />}</Short>
        </Row>
        <section className="proof">
          <h2>{copy.test}</h2>
          <p>{copy.testText}</p>
          <Short film={PROOF}>{(t) => <Proof t={t} />}</Short>
          <Record />
        </section>
        <Row title={copy.both} text={copy.bothText}>
          <Short film={BOTH}>{(t) => <Both t={t} />}</Short>
        </Row>
        <Row title={copy.faq}>
          <Question ask={copy.q1} isOpen>
            <p>{copy.a1}</p>
            <p>{copy.a1Agents}</p>
          </Question>
          <Question ask={copy.q2}>
            <p>{copy.a2}</p>
          </Question>
          <Question ask={copy.q3}>
            <p>{copy.a3}</p>
          </Question>
        </Row>
        <Last />
      </main>
      <Footer locale={locale} />
    </CopyProvider>
  </TextsProvider>
);

interface QuestionProps {
  ask: string;
  /** 初めから開いておくか */
  isOpen?: boolean;
  /** 答え */
  children: ReactNode;
}

/** よくある質問の1組。押すと答えが開く。1つ開いても、ほかは閉じない。 */
const Question = ({ ask, isOpen, children }: QuestionProps) => (
  <details className="question" open={isOpen}>
    <summary>
      <h3>{ask}</h3>
    </summary>
    {children}
  </details>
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
