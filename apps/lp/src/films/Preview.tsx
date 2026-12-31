import { go, mix } from "@app/tutorial/stage/motion";
import { around, type Box } from "@app/tutorial/stage/parts";
import { memo, useId } from "react";
import { useCopy } from "../copy";
import { Lights, Window } from "./Pane";
import { Button, KINDS, Switches, Toast } from "./Toast";

/** 先頭の絵で撮る画面。開発中の、通知を試すページ。 */
const BROWSER: Box = { x: 0.5, y: 0.5, width: 728, height: 476 };
const BODY: Box = { x: 32, y: 100, width: 664, height: 328 };
/** 撮る範囲。ページの中身より、少し大きい。 */
export const RANGE = around(BODY, 8);

/** 通知が出る場所 */
const PANEL: Box = { x: 298, y: BODY.y, width: 398, height: BODY.height };
const SEND: Box = { x: PANEL.x + 12, y: BODY.y + 274, width: 206, height: 42 };

/** 送るボタンを押す時刻と、最後の通知が出終わる時刻（操作を始めてからの秒） */
const TAPS = [0.5, 1, 1.5];
export const RUN = 2.5;
/** 通知の並ぶ間 */
const STEP = 86;

/** 直す前の動き。上から落ちて、床で3回はねる。床からの高さを 1 から 0 で返す。 */
const HOPS = [
  { from: 0.28, to: 0.62, height: 0.5 },
  { from: 0.62, to: 0.86, height: 0.22 },
  { from: 0.86, to: 1, height: 0.07 },
];
function bounce(at: number) {
  if (at < HOPS[0].from) return 1 - (at / HOPS[0].from) ** 2;
  const hop = HOPS.find(({ to }) => at < to);
  if (!hop) return 0;
  const x = (at - hop.from) / (hop.to - hop.from);
  return hop.height * 4 * x * (1 - x);
}

/** 通知の、出てくる途中のずれ。直した後は、横からすべって入る。 */
function offsetAt(s: number, tap: number, isFixed: boolean) {
  if (isFixed) return { x: mix(PANEL.width, 0, go(s, tap + 0.05, tap + 0.5)), y: 0 };
  return { x: 0, y: -90 * bounce(Math.min(1, Math.max(0, (s - tap - 0.05) / 0.95))) };
}

const isPressed = (s: number) => TAPS.some((at) => s > at - 0.06 && s < at + 0.1);

/** 送るボタンを押しに行くカーソル */
export function handAt(s: number) {
  const come = go(s, 0, 0.4);
  return {
    x: mix(SEND.x + 250, SEND.x + 150, come),
    y: mix(SEND.y - 50, SEND.y + 22, come),
    isDown: isPressed(s),
  };
}

interface TryingProps {
  /** 操作を始めてからの秒 */
  s: number;
  /** 直した後か */
  isFixed: boolean;
}

/** 通知を続けて3つ送る。直す前と後で、出てくる動きだけが違う。 */
export const Trying = memo(({ s, isFixed }: TryingProps) => {
  const { news } = useCopy();
  const id = useId();
  return (
    <g className="log">
      <rect {...RANGE} className="paper" />
      <Switches x={BODY.x} y={BODY.y + 28} width={234} step={62} />
      <rect {...PANEL} rx={12} className="bar" />
      <Button {...SEND} isDown={isPressed(s)}>
        {news.send}
      </Button>
      <clipPath id={id}>
        <rect {...PANEL} rx={12} />
      </clipPath>
      <g clipPath={`url(#${id})`}>
        {KINDS.map((kind, index) => {
          if (s <= TAPS[index] + 0.05) return null;
          const { x, y } = offsetAt(s, TAPS[index], isFixed);
          return (
            <Toast
              key={kind}
              kind={kind}
              x={PANEL.x + 12 + x}
              y={PANEL.y + 12 + index * STEP + y}
              width={PANEL.width - 24}
            />
          );
        })}
      </g>
    </g>
  );
});

/** 開発中のページを開いたブラウザー */
export const Browser = memo(() => {
  const { news } = useCopy();
  const { x, y, width } = BROWSER;
  return (
    <>
      <Window box={BROWSER} />
      <path
        d={`M${x} ${y + 40}v-29a11 11 0 0 1 11-11h${width - 22}a11 11 0 0 1 11 11v29z`}
        className="bar"
      />
      <Lights x={x} y={y} />
      <rect x={x + 200} y={y + 8} width={width - 400} height={25} rx={6} className="place" />
      <text x={x + width / 2} y={y + 25} fontSize={12.5} textAnchor="middle" className="sub">
        localhost:5173/notifications
      </text>
      <text x={BODY.x} y={76} fontSize={22} fontWeight={700}>
        {news.title}
      </text>
      <rect {...BROWSER} rx={11} className="edge" />
    </>
  );
});
