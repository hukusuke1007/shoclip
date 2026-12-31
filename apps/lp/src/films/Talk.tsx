import { useTexts } from "@app/texts";
import { go, isBlinkOn, mix, seen, widthOf } from "@app/tutorial/stage/motion";
import { between, type Box, Fade, middle, Photo, PlayMark } from "@app/tutorial/stage/parts";
import { useId } from "react";
import { useCopy } from "../copy";
import { Lights, Step, Window } from "./Pane";
import { RANGE, RUN, Trying } from "./Preview";

const AGENT: Box = { x: 718, y: 36, width: 401.5, height: 485.5 };
const LEFT = AGENT.x + 20;
const WIDE = AGENT.width - 40;
const BOTTOM = AGENT.y + AGENT.height - 16;
const RATIO = RANGE.height / RANGE.width;

/** 入力欄。写真が近づくと上へ広がり、送ると戻る。 */
const SHUT: Box = { x: LEFT, y: BOTTOM - 40, width: WIDE, height: 40 };
const OPEN: Box = { x: LEFT, y: BOTTOM - 120, width: WIDE, height: 120 };
/** 送った頼みごと */
const SAID: Box = { x: LEFT, y: AGENT.y + 56, width: WIDE, height: 62 };
/** 入力欄の動画、送った後の動画、エージェントが撮った動画のコマ */
export const HELD: Box = { x: LEFT + 12, y: OPEN.y + 12, width: 132, height: 132 * RATIO };
const GIVEN: Box = { x: LEFT + 10, y: SAID.y + 10, width: 42 / RATIO, height: 42 };
export const SHOT: Box = { x: LEFT + 18, y: AGENT.y + 262, width: 232, height: 232 * RATIO };
/** エージェントに見せるコマの時刻。MCP は、動画のコマを時刻つきで並べて返す。 */
const FRAMES = [0.8, 0.9, 1.3, RUN];

/** 渡し始めてからの時刻（秒） */
export const AT = {
  opens: 1.9,
  drops: 2.5,
  types: 3,
  typed: 3.7,
  sends: 4.3,
  edits: 5.2,
  turns: 6.2,
  shoots: 6.5,
  replays: 6.7,
  flies: 9.2,
  lands: 9.9,
  answers: 10.6,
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
  const { talk } = useCopy();
  const send = go(t, AT.sends, AT.sends + 0.6);
  return (
    <Fade opacity={1 - send}>
      <g transform={`translate(0 ${-70 * send})`}>
        <rect {...SAID} height={40} rx={9} className="said" />
        <text x={LEFT + 14} y={SAID.y + 25} fontSize={14}>
          {talk.asked}
        </text>
        <Step x={LEFT} y={SAID.y + 72} isCode>
          Write src/pages/Notifications.tsx<tspan className="plus"> +118</tspan>
        </Step>
        <Step x={LEFT} y={SAID.y + 100} isCode>
          Write src/Toasts.tsx<tspan className="plus"> +64</tspan>
        </Step>
        <Step x={LEFT} y={SAID.y + 128}>
          {talk.made}
        </Step>
      </g>
    </Fade>
  );
}

/** 入力欄と、そこから上へ送る頼みごと */
function Request({ t }: { t: number }) {
  const { ask } = useCopy().talk;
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
            <Trying s={RUN} isFixed={false} />
          </Photo>
          <PlayMark {...middle(photo)} r={mix(11, 9, send)} />
          <text
            x={send < 0.5 ? HELD.x + 2 : photo.x + photo.width + 12}
            y={mix(BOTTOM - 17, SAID.y + 36, send)}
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

/** エージェントが直した所と、録画して確かめたコマ */
function Work({ t }: { t: number }) {
  const { fixed } = useCopy().talk;
  const change = { x: LEFT + 18, width: WIDE - 18, height: 22 };
  const spread = go(t, AT.lands, AT.lands + 0.3);
  return (
    <>
      <Fade opacity={seen(t, AT.edits, Infinity)}>
        <Step x={LEFT} y={AGENT.y + 144} isDone={t > AT.turns} isCode>
          Edit src/Toasts.tsx<tspan className="plus"> +1</tspan>
          <tspan className="minus"> −1</tspan>
        </Step>
        <rect {...change} y={AGENT.y + 157} className="old" />
        <rect {...change} y={AGENT.y + 179} className="new" />
        <text x={LEFT + 26} y={AGENT.y + 172.5} className="code minus">
          - animation: &quot;bounce 0.9s&quot;
        </text>
        <text x={LEFT + 26} y={AGENT.y + 194.5} className="code plus">
          + animation: &quot;slide-in 0.4s&quot;
        </text>
      </Fade>
      <Fade opacity={seen(t, AT.shoots, Infinity)}>
        <Step x={LEFT} y={AGENT.y + 226} isCode>
          start_recording
        </Step>
      </Fade>
      <Fade opacity={seen(t, AT.flies - 0.1, Infinity)}>
        <Step x={LEFT} y={AGENT.y + 250} isDone={t > AT.lands} isCode>
          stop_recording
        </Step>
      </Fade>
      {t >= AT.lands && spread < 1 && <Taken to={SHOT} />}
      <Fade opacity={spread}>
        {FRAMES.map((at, index) => (
          <Frame key={at} at={at} index={index} />
        ))}
      </Fade>
      <Fade opacity={seen(t, AT.answers, Infinity)}>
        <Step x={LEFT} y={AGENT.y + 404}>
          {fixed}
        </Step>
      </Fade>
    </>
  );
}

/** 時刻つきのコマ */
function Frame({ at, index }: { at: number; index: number }) {
  const [width, height] = [SHOT.width / 2 - 2, SHOT.height / 2 - 2];
  const x = SHOT.x + (index % 2) * (width + 4);
  const y = SHOT.y + Math.floor(index / 2) * (height + 4);
  return (
    <>
      <Photo from={RANGE} to={{ x, y, width, height }} rx={4}>
        <Trying s={at} isFixed />
      </Photo>
      <rect x={x + 4} y={y + height - 16} width={30} height={12} rx={3} className="film" />
      <text x={x + 19} y={y + height - 7} fontSize={8.5} textAnchor="middle" className="stamp">
        {at.toFixed(1)} s
      </text>
    </>
  );
}

/** エージェントが録画した範囲 */
export const Taken = ({ to }: { to: Box }) => (
  <Photo from={RANGE} to={to}>
    <Trying s={RUN} isFixed />
  </Photo>
);
