import { go, isBlinkOn, mix, seen, snap, widthOf } from "@app/tutorial/stage/motion";
import {
  between,
  type Box,
  Fade,
  KeyCaps,
  Notice,
  Photo,
  photoBox,
} from "@app/tutorial/stage/parts";
import { useTexts } from "@app/texts";
import { useCopy } from "../copy";
import { useOs } from "../os";
import { Pane, Step, Veil } from "./Pane";
import type { Short } from "./parts";
import { LAST, spent, useNotation } from "./runs";
import { Selecting } from "./Selecting";

export const PASTE: Short = {
  length: 10,
  still: 8,
  view: { width: 627, height: 336, crop: 400 },
};

const PAGE: Box = { x: 0.5, y: 0.5, width: 372, height: 264 };
const RANGE: Box = { x: 14, y: 44, width: 318, height: 208 };
const AGENT: Box = { x: 352, y: 36, width: 272.5, height: 296 };
const LEFT = AGENT.x + 14;
/** エージェントの入力欄 */
const ENTRY: Box = { x: LEFT, y: 212, width: AGENT.width - 28, height: 106 };
/** カニが持つ写真と、入力欄に入った写真 */
const HELD = photoBox(173, 128, RANGE);
const SMALL: Box = {
  x: LEFT + 11,
  y: ENTRY.y + 11,
  width: 92,
  height: (92 * RANGE.height) / RANGE.width,
};
/** 撮った時刻、貼った時刻、初めに戻る前に、撮ったものが消える時刻 */
const [TOOK, PASTED, END] = [2.3, 4.7, PASTE.length - 0.3];

/** 5 km ごとの記録 */
const LAPS = [
  ["5 km", "26:31", "5:18"],
  ["10 km", "26:44", "5:21"],
  ["15 km", "26:38", "5:20"],
  ["20 km", "26:50", "5:22"],
];

/** 表を画像で撮り、エージェントの入力欄に貼って、頼みごとを書く。 */
export function Paste({ t }: { t: number }) {
  const keys = useOs();
  const fly = go(t, PASTED, PASTED + 0.7);
  const down = (from: number) => (t < from + 0.7 ? Math.ceil((t - from) / 0.12) : 0);
  const pan = mix(120, -120, go(t, PASTED - 0.2, PASTED + 0.6) - go(t, END, PASTE.length));
  return (
    <g className="pan" style={{ "--pan": `${pan}px` }}>
      <Pane box={PAGE} url="localhost:5173/2026/12/31">
        <Day />
      </Pane>
      <Fade opacity={seen(t, TOOK, END)}>
        <Veil box={PAGE} />
        <g transform={`translate(0 ${mix(6, 0, go(t, TOOK - 0.2, TOOK + 0.35))})`}>
          <Notice photo={HELD} turn={snap(t, TOOK + 0.35, TOOK + 1.1)}>
            <Photo from={RANGE} to={HELD} rx={9}>
              <Day />
            </Photo>
          </Notice>
        </g>
      </Fade>
      <Asked t={t} isIn={fly === 1 && t < END} />
      <Fade opacity={seen(t, 1.2, TOOK + 0.05, 0.12)}>
        <Selecting range={RANGE} at={go(t, 1.4, 2.15)} windows={[PAGE, AGENT]} />
      </Fade>
      {/* 貼っても、カニの写真は残る。写しを飛ばす。 */}
      <Fade opacity={seen(t, PASTED, END, 0.1)}>
        <Photo from={RANGE} to={between(HELD, SMALL, fly)} rx={mix(9, 5, fly)}>
          <Day />
        </Photo>
      </Fade>
      {/* キーは、窓の下に出す。 */}
      <g transform="translate(-90 72)">
        <Fade opacity={seen(t, 0.2, 1.35)}>
          <KeyCaps shortcut={keys.image} down={down(0.7)} />
        </Fade>
        <Fade opacity={seen(t, 3.7, PASTED + 0.15)}>
          <KeyCaps shortcut={keys.paste} down={down(4.2)} />
        </Fade>
      </g>
    </g>
  );
}

/** 走った日のページの、撮る所 */
function Day() {
  const { story, day } = useCopy();
  const { dateOf, lengthOf } = useNotation();
  return (
    <g fontSize={13}>
      <rect {...RANGE} className="paper" />
      <text x={30} y={76} fontSize={18} fontWeight={700}>
        {story.half}
      </text>
      <text x={30} y={98} className="sub">
        {dateOf(LAST)} · {lengthOf(21.1)} · {spent(21.1)}
      </text>
      <text x={30} y={132} className="sub">
        {day.lap}
      </text>
      <text x={196} y={132} textAnchor="end" className="sub">
        {day.time}
      </text>
      <text x={316} y={132} textAnchor="end" className="sub">
        {day.pace}
      </text>
      {LAPS.map(([lap, time, pace], index) => (
        <g key={lap}>
          <path d={`M30 ${141 + index * 26}h286`} className="rule" />
          <text x={30} y={159 + index * 26}>
            {lap}
          </text>
          <text x={196} y={159 + index * 26} textAnchor="end" fontWeight={600}>
            {time}
          </text>
          <text x={316} y={159 + index * 26} textAnchor="end" className="sub">
            {pace}
          </text>
        </g>
      ))}
    </g>
  );
}

/** エージェントの窓。写真が入ったら（`isIn`）、その下に頼みごとを書く。 */
function Asked({ t, isIn }: { t: number; isIn: boolean }) {
  const { agents } = useTexts();
  const { day } = useCopy();
  const typed = day.ask.slice(0, Math.round(day.ask.length * go(t, PASTED + 1, PASTED + 2.5)));
  return (
    <g className="agent">
      <Pane box={AGENT} title={agents.title}>
        <rect x={LEFT} y={80} width={ENTRY.width} height={34} rx={8} className="said" />
        <text x={LEFT + 12} y={101.5}>
          {day.asked}
        </text>
        <Step x={LEFT} y={139} isCode>
          Write src/pages/Day.tsx<tspan className="plus"> +92</tspan>
        </Step>
        <Step x={LEFT} y={164}>
          {day.made}
        </Step>
        <rect {...ENTRY} rx={9} className="entry" />
        {isBlinkOn(t) && (
          <rect
            x={LEFT + 13 + (isIn ? widthOf(typed, 13) : 0)}
            y={isIn ? 293 : 225}
            width={1.5}
            height={15}
            className="caret"
          />
        )}
        {isIn && (
          <text x={LEFT + 12} y={305}>
            {typed}
          </text>
        )}
      </Pane>
    </g>
  );
}
