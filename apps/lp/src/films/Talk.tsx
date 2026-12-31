import { useTexts } from "@app/texts";
import { go, isBlinkOn, mix, seen, widthOf } from "@app/tutorial/stage/motion";
import { between, type Box, Fade, middle, Photo, PlayMark } from "@app/tutorial/stage/parts";
import { type ReactNode, useId } from "react";
import { useCopy } from "../copy";
import { LAST, Lights, RANGE, RunChart, Window } from "./RunLog";

const AGENT: Box = { x: 718, y: 36, width: 401.5, height: 485.5 };
const LEFT = AGENT.x + 20;
const WIDE = AGENT.width - 40;
const BOTTOM = AGENT.y + AGENT.height - 16;
const RATIO = RANGE.height / RANGE.width;

/** 入力欄。写真が近づくと上へ広がり、送ると戻る。 */
const SHUT: Box = { x: LEFT, y: BOTTOM - 40, width: WIDE, height: 40 };
const OPEN: Box = { x: LEFT, y: BOTTOM - 108, width: WIDE, height: 108 };
/** 送った頼みごと */
const SAID: Box = { x: LEFT, y: AGENT.y + 56, width: WIDE, height: 62 };
/** 入力欄の動画、送った後の動画、エージェントが撮った写真 */
export const HELD: Box = { x: LEFT + 12, y: OPEN.y + 12, width: 132, height: 132 * RATIO };
const GIVEN: Box = { x: LEFT + 10, y: SAID.y + 10, width: 42 / RATIO, height: 42 };
export const SHOT: Box = { x: LEFT + 18, y: AGENT.y + 262, width: 236, height: 236 * RATIO };

/** 渡し始めてからの時刻（秒） */
export const AT = {
  opens: 1.9,
  drops: 2.5,
  types: 3,
  typed: 4.4,
  sends: 4.9,
  edits: 5.9,
  turns: 6.9,
  shoots: 7.7,
  flies: 8.6,
  lands: 9.4,
  answers: 10.1,
};

interface TalkProps {
  t: number;
  /** 会話の濃さ。初めの会話に戻る間だけ、薄くする */
  opacity: number;
}

/** エージェントの窓。動画と頼みごとを受け取り、直し、自分で撮って確かめる。 */
export function Talk({ t, opacity }: TalkProps) {
  const { agents } = useTexts();
  const id = useId();
  return (
    <g className="agent">
      <Window box={AGENT} />
      <Lights x={AGENT.x} y={AGENT.y} />
      <text x={middle(AGENT).x} y={AGENT.y + 25} fontSize={13} fontWeight={600} textAnchor="middle">
        {agents.title}
      </text>
      <clipPath id={id}>
        <rect {...AGENT} y={AGENT.y + 44} />
      </clipPath>
      <g clipPath={`url(#${id})`} opacity={opacity}>
        <Before t={t} />
        <Request t={t} />
        <Work t={t} />
      </g>
    </g>
  );
}

/** 前の会話。頼みごとを送ると、上へ流れて消える。 */
function Before({ t }: { t: number }) {
  const { story } = useCopy();
  const send = go(t, AT.sends, AT.sends + 0.6);
  return (
    <Fade opacity={1 - send}>
      <g transform={`translate(0 ${-70 * send})`}>
        <rect {...SAID} height={40} rx={9} className="said" />
        <text x={LEFT + 14} y={SAID.y + 25} fontSize={14}>
          {story.asked}
        </text>
        <Step y={SAID.y + 72} isCode>
          Write src/pages/Month.tsx<tspan className="plus"> +118</tspan>
        </Step>
        <Step y={SAID.y + 100} isCode>
          Write src/RunChart.tsx<tspan className="plus"> +64</tspan>
        </Step>
        <Step y={SAID.y + 128}>{story.made}</Step>
      </g>
    </Fade>
  );
}

/** 入力欄と、そこから上へ送る頼みごと */
function Request({ t }: { t: number }) {
  const { ask } = useCopy().story;
  const send = go(t, AT.sends, AT.sends + 0.6);
  const open = go(t, AT.opens, AT.opens + 0.4);
  const typed = ask.slice(0, Math.round(ask.length * go(t, AT.types, AT.typed)));
  const photo = between(HELD, GIVEN, send);
  const isEmpty = t < AT.drops || send > 0;
  return (
    <>
      <rect
        {...between(SHUT, OPEN, send > 0 ? 1 - send : open)}
        rx={9}
        className={t > AT.opens && t < AT.drops ? "entry is-over" : "entry"}
      />
      {/* 送っている途中は、文字を写真に重ねない。 */}
      <rect {...between(OPEN, SAID, send)} rx={9} className="said" opacity={send} />
      {t >= AT.drops && (
        <>
          <Photo from={RANGE} to={photo}>
            <RunChart day={LAST} />
          </Photo>
          <PlayMark {...middle(photo)} r={mix(11, 9, send)} />
          <text
            x={send < 0.5 ? HELD.x + 2 : photo.x + photo.width + 12}
            y={mix(BOTTOM - 18, SAID.y + 36, send)}
            fontSize={14}
            opacity={Math.abs(2 * send - 1)}
          >
            {typed}
          </text>
        </>
      )}
      {(send === 0 || send === 1) && isBlinkOn(t) && (
        <rect
          x={isEmpty ? LEFT + 14 : HELD.x + 3.5 + widthOf(typed, 14)}
          y={BOTTOM - (isEmpty ? 28 : 31)}
          width={1.5}
          height={17}
          className="caret"
        />
      )}
    </>
  );
}

/** エージェントが直した所と、撮って確かめた写真 */
function Work({ t }: { t: number }) {
  const { fixed } = useCopy().story;
  const change = { x: LEFT + 18, width: WIDE - 18, height: 22 };
  return (
    <>
      <Fade opacity={seen(t, AT.edits, Infinity)}>
        <Step y={AGENT.y + 148} isDone={t > AT.turns} isCode>
          Edit src/RunChart.tsx<tspan className="plus"> +1</tspan>
          <tspan className="minus"> −1</tspan>
        </Step>
        <rect {...change} y={AGENT.y + 162} className="old" />
        <rect {...change} y={AGENT.y + 184} className="new" />
        <text x={LEFT + 26} y={AGENT.y + 177.5} className="code minus">
          - left = x + 14
        </text>
        <text x={LEFT + 26} y={AGENT.y + 199.5} className="code plus">
          {"+ left = x + 152 > width ? x - 152 : x + 14"}
        </text>
      </Fade>
      <Fade opacity={seen(t, AT.shoots, Infinity)}>
        <Step y={AGENT.y + 238} isDone={t > AT.lands} isCode>
          take_screenshot
        </Step>
      </Fade>
      {t >= AT.lands && <Taken to={SHOT} />}
      <Fade opacity={seen(t, AT.answers, Infinity)}>
        <Step y={AGENT.y + 384}>{fixed}</Step>
      </Fade>
    </>
  );
}

/** エージェントが撮った写真 */
export const Taken = ({ to }: { to: Box }) => (
  <Photo from={RANGE} to={to}>
    <RunChart day={LAST} fixed={1} />
  </Photo>
);

interface StepProps {
  y: number;
  isDone?: boolean;
  isCode?: boolean;
  children: ReactNode;
}

/** エージェントがしたことの1行 */
const Step = ({ y, isDone = true, isCode = false, children }: StepProps) => (
  <>
    <circle cx={LEFT + 4} cy={y - 4.5} r={3.5} className={isDone ? "dot is-done" : "dot"} />
    <text x={LEFT + 18} y={y} fontSize={isCode ? 12.5 : 14} className={isCode ? "code" : undefined}>
      {children}
    </text>
  </>
);
