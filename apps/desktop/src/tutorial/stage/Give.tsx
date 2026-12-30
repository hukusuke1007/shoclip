import { useTexts } from "../../texts";
import { Chart, RANGE, SHOT, Veil } from "./Chart";
import { go, isBlinkOn, mix, seen } from "./motion";
import {
  AppWindow,
  between,
  type Box,
  Fade,
  HEIGHT,
  middle,
  Notice,
  Photo,
  photoBox,
  PlayMark,
  Pointer,
  Typed,
  WIDTH,
} from "./parts";

const AGENT: Box = { x: 22, y: 44, width: 250, height: 206 };
/** エージェントの入力欄 */
const FIELD: Box = { x: 36, y: 162, width: 222, height: 74 };
/** 入力欄に入った写真 */
const SMALL: Box = { x: 46, y: 172, width: 62, height: (62 * RANGE.height) / RANGE.width };
/** エージェントの隣へ動いた後の写真 */
const HELD = photoBox(414, 142, RANGE);
/** 運んでいる写真。入力欄の上に着いたとき */
const MOVED: Box = { x: 92, y: 146, width: 122, height: (122 * RANGE.height) / RANGE.width };
/** 写真を放した後の、カーソルの場所 */
export const REST = middle(MOVED);

/** 写真をつかむ時刻と、放す時刻 */
const [GRABBED, DROPPED] = [1.6, 3];

interface GiveProps {
  t: number;
  /** 次の場面が重なる時刻 */
  next: number;
  /** 消える時刻 */
  end: number;
}

/**
 * カニが差し出す動画を、エージェントの入力欄へドラッグして渡し、頼みごとを書く。
 *
 * 撮った後の知らせが出ている所から始まる。知らせが右へ動く間に、後ろのアプリが薄れ、左からエージェントの窓が入る。
 */
export function Give({ t, next, end }: GiveProps) {
  const slide = go(t, 0, 0.9);
  const held = between(SHOT, HELD, slide);
  const carried = between(held, MOVED, go(t, GRABBED + 0.1, 2.6));
  const photo = t < DROPPED ? carried : between(MOVED, SMALL, go(t, DROPPED, DROPPED + 0.3));
  const picture = (
    <>
      <Photo from={RANGE} to={photo} rx={mix(9, 4, go(t, GRABBED, 2.6))}>
        <Chart />
      </Photo>
      <PlayMark {...middle(photo)} r={Math.max(7, (14 * photo.width) / SHOT.width)} />
    </>
  );
  return (
    <Fade opacity={seen(t, -1, end)}>
      <Veil />
      <rect width={WIDTH} height={HEIGHT} fill="var(--back)" fillOpacity={go(t, 0, 0.7)} />
      <g transform={`translate(${mix(-AGENT.x - AGENT.width - 8, 0, slide)} 0)`}>
        <Agent t={t} />
      </g>
      {/* 本物と同じように、つかんだ写真は、カニの後ろを通る。 */}
      {t >= GRABBED && picture}
      <Fade opacity={seen(t, -1, DROPPED + 0.5)}>
        <Notice photo={held} turn={t < GRABBED ? undefined : [10, 10]}>
          {t < GRABBED && picture}
        </Notice>
      </Fade>
      <Hand t={t} photo={carried} until={next} />
    </Fade>
  );
}

/** エージェントの窓。写真が入力欄に着くと縁が光り、放した後は、続けて頼みごとを書ける。 */
function Agent({ t }: { t: number }) {
  const { agents, tutorial } = useTexts();
  const isOver = t > 2.35 && t < DROPPED;
  return (
    <>
      <AppWindow {...AGENT} />
      <text x={middle(AGENT).x} y={AGENT.y + 18.5} fontWeight={600} textAnchor="middle">
        {agents.title}
      </text>
      <path className="line" d="M40 88h118M40 104h164M40 120h92" />
      <rect
        {...FIELD}
        rx={8}
        fill="var(--side)"
        stroke={isOver ? "var(--wait)" : "var(--off)"}
        strokeWidth={isOver ? 2.5 : 1}
      />
      <Typed
        x={SMALL.x + 1}
        y={226}
        text={tutorial.message}
        at={go(t, 3.6, 4.9)}
        hasCaret={t > DROPPED + 0.4 && isBlinkOn(t)}
      />
    </>
  );
}

/** 写真をつかみに来て、運び、放した所に残るカーソル */
function Hand({ t, photo, until }: { t: number; photo: Box; until: number }) {
  if (t >= until) return null;
  const hand = middle(photo);
  const come = go(t, 0.7, 1.5);
  return (
    <Fade opacity={seen(t, 0.6, Infinity)}>
      <Pointer
        x={mix(300, hand.x, come)}
        y={mix(262, hand.y, come)}
        isDown={t > GRABBED && t < DROPPED}
      />
    </Fade>
  );
}
