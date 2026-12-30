import { around, type Box, photoBox } from "./parts";

/** 録画の長さ */
export const REEL = 2.5;

const CARD: Box = { x: 220, y: 78, width: 224, height: 120 };
/** 撮る範囲 */
export const RANGE = around(CARD, 10);
/** 撮られるアプリの窓 */
export const WINDOW: Box = { x: 44, y: 42, width: 464, height: 250 };
/** 撮った後の知らせの写真 */
export const SHOT = photoBox(RANGE.x + RANGE.width / 2, RANGE.y + RANGE.height / 2 - 4, RANGE);

/** 知らせの後ろの窓を薄くして、撮ったものを見分けられるようにする。 */
export function Veil({ box = WINDOW }: { box?: Box }) {
  return <rect {...box} rx={9} fill="var(--panel)" fillOpacity={0.78} />;
}

const BARS = [0.42, 0.66, 0.5, 0.82, 0.6, 0.94, 0.74];

/** 撮られるもの。録画している間（`t` が 0 から `REEL` まで）は、棒が動く。 */
export function Chart({ t = 0 }: { t?: number }) {
  const { x, y, width, height } = CARD;
  const step = (width - 24) / BARS.length;
  const sway = 0.26 * Math.sin(Math.PI * Math.min(1, Math.max(0, t / REEL)));
  return (
    <>
      <rect {...CARD} rx={7} fill="var(--side)" stroke="var(--line)" />
      <path className="line" d={`M${x + 14} ${y + 16}h76M${x + 14} ${y + 27}h45`} />
      {BARS.map((bar, index) => {
        const tall = (height - 46) * Math.min(1, bar + sway * Math.sin(t * 5 + index * 0.9));
        return (
          <rect
            key={bar}
            x={x + 12 + step * (index + 0.16)}
            y={y + height - 10 - tall}
            width={step * 0.68}
            height={tall}
            rx={2.5}
            fill="var(--off)"
          />
        );
      })}
    </>
  );
}
