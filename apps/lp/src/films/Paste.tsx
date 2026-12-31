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
import { useId } from "react";
import { useCopy } from "../copy";
import { useOs } from "../os";
import { Pane, Step, Veil } from "./Pane";
import type { Short } from "./parts";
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

/** 崩れた一覧を画像で撮り、エージェントの入力欄に貼って、頼みごとを書く。 */
export function Paste({ t }: { t: number }) {
  const keys = useOs();
  const fly = go(t, PASTED, PASTED + 0.7);
  const down = (from: number) => (t < from + 0.7 ? Math.ceil((t - from) / 0.12) : 0);
  const pan = mix(120, -120, go(t, PASTED - 0.2, PASTED + 0.6) - go(t, END, PASTE.length));
  return (
    <g className="pan" style={{ "--pan": `${pan}px` }}>
      <Pane box={PAGE} url="localhost:5173/inbox">
        <Inbox />
      </Pane>
      <Fade opacity={seen(t, TOOK, END)}>
        <Veil box={PAGE} />
        <g transform={`translate(0 ${mix(6, 0, go(t, TOOK - 0.2, TOOK + 0.35))})`}>
          <Notice photo={HELD} turn={snap(t, TOOK + 0.35, TOOK + 1.1)}>
            <Photo from={RANGE} to={HELD} rx={9}>
              <Inbox />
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
          <Inbox />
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

/** 通知の一覧。長い文が折り返して、下の行に重なっている。 */
function Inbox() {
  const id = useId();
  const { news, inbox } = useCopy();
  const rows: [string[], number][] = [
    [[news.comment], 3],
    [inbox.long, 8],
    [[news.build], 21],
    [[inbox.merged], 46],
  ];
  return (
    <g fontSize={13}>
      <clipPath id={id}>
        <rect {...RANGE} />
      </clipPath>
      <g clipPath={`url(#${id})`}>
        <rect {...RANGE} className="paper" />
        <text x={30} y={76} fontSize={18} fontWeight={700}>
          {inbox.title}
        </text>
        {rows.map(([lines, ago], index) => {
          const y = 114 + index * 38;
          return (
            <g key={ago}>
              {index > 0 && <path d={`M30 ${y - 23}h286`} className="rule" />}
              <circle cx={40} cy={y - 4.5} r={9} className="run" />
              {lines.map((line, turn) => (
                <text key={line} x={58} y={y + turn * 18}>
                  {line}
                </text>
              ))}
              <text x={316} y={y} fontSize={12} textAnchor="end" className="sub">
                {inbox.ago.replace("{n}", String(ago))}
              </text>
            </g>
          );
        })}
      </g>
    </g>
  );
}

/** エージェントの窓。写真が入ったら（`isIn`）、その下に頼みごとを書く。 */
function Asked({ t, isIn }: { t: number; isIn: boolean }) {
  const { agents } = useTexts();
  const { inbox } = useCopy();
  const typed = inbox.ask.slice(0, Math.round(inbox.ask.length * go(t, PASTED + 1, PASTED + 1.8)));
  return (
    <g className="agent">
      <Pane box={AGENT} title={agents.title}>
        <rect x={LEFT} y={80} width={ENTRY.width} height={34} rx={8} className="said" />
        <text x={LEFT + 12} y={101.5}>
          {inbox.asked}
        </text>
        <Step x={LEFT} y={139} isCode>
          Write src/pages/Inbox.tsx<tspan className="plus"> +92</tspan>
        </Step>
        <Step x={LEFT} y={164}>
          {inbox.made}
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
