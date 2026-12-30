import { useTexts } from "../../texts";
import { Chart, RANGE } from "./Chart";
import { go, isBlinkOn, mix, seen, snap } from "./motion";
import {
  AppWindow,
  between,
  type Box,
  Fade,
  HEIGHT,
  Notice,
  Photo,
  photoBox,
  Pointer,
  Typed,
  WIDTH,
} from "./parts";

const AGENT: Box = { x: 22, y: 44, width: 250, height: 206 };
/** エージェントの入力欄 */
const FIELD: Box = { x: 36, y: 162, width: 222, height: 74 };
/** 入力欄に入った写真 */
const SMALL: Box = { x: 46, y: 172, width: 62, height: (62 * RANGE.height) / RANGE.width };
const HELD = photoBox(414, 142, RANGE);
/** 運んでいる写真。入力欄の上に着いたとき */
const MOVED: Box = { x: 92, y: 146, width: 122, height: (122 * RANGE.height) / RANGE.width };

/** 写真をつかむ時刻と、放す時刻 */
const [GRABBED, DROPPED] = [1.2, 2.6];

const middle = (box: Box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

/** カニが差し出す写真を、エージェントの入力欄へドラッグして渡し、頼みごとを書く。 */
export function Give({ t, length }: { t: number; length: number }) {
  const { agents, tutorial } = useTexts();
  const isHeld = t > GRABBED && t < DROPPED;
  const carried = between(HELD, MOVED, go(t, GRABBED + 0.1, 2.2));
  const photo = t < DROPPED ? carried : between(MOVED, SMALL, go(t, DROPPED, DROPPED + 0.3));
  const hand = middle(isHeld ? carried : t < GRABBED ? HELD : MOVED);
  const come = go(t, 0.4, 1.1);
  const picture = (
    <Photo from={RANGE} to={photo} rx={mix(9, 4, go(t, GRABBED, 2.2))}>
      <Chart />
    </Photo>
  );
  return (
    <Fade opacity={seen(t, 0, length)}>
      <rect width={WIDTH} height={HEIGHT} fill="var(--back)" />
      <AppWindow {...AGENT} />
      <text x={middle(AGENT).x} y={AGENT.y + 18.5} fontWeight={600} textAnchor="middle">
        {agents.title}
      </text>
      <path className="line" d="M40 88h118M40 104h164M40 120h92" />
      <rect
        {...FIELD}
        rx={8}
        fill="var(--side)"
        stroke={isHeld && t > 1.9 ? "var(--wait)" : "var(--off)"}
        strokeWidth={isHeld && t > 1.9 ? 2.5 : 1}
      />
      {/* 本物と同じように、つかんだ写真は、カニの後ろを通る。 */}
      {t >= GRABBED && picture}
      <Fade opacity={seen(t, 0, DROPPED + 0.5)}>
        <Notice photo={HELD} turn={t < GRABBED ? snap(t, 0.2, 0.9) : [10, 10]}>
          {t < GRABBED && picture}
        </Notice>
      </Fade>
      {/* 渡したものに続けて、頼みごとを書ける。 */}
      <Typed
        x={SMALL.x + 1}
        y={226}
        text={tutorial.message}
        at={go(t, 3.2, 4.5)}
        hasCaret={t > DROPPED + 0.4 && isBlinkOn(t)}
      />
      <Pointer x={mix(300, hand.x, come)} y={mix(258, hand.y, come)} isDown={isHeld} />
    </Fade>
  );
}
