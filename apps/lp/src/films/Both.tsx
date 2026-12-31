import { useTexts } from "@app/texts";
import { Recording, stopBox } from "@app/tutorial/stage/capture";
import { go, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  around,
  type Box,
  Fade,
  middle,
  Notice,
  Photo,
  photoBox,
  PlayMark,
  Pointer,
} from "@app/tutorial/stage/parts";
import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { useIsLive } from "../look";
import { Pane, Veil } from "./Pane";
import { clock, type Short } from "./parts";
import { LAST, RUNS, TOTAL, useNotation } from "./runs";
import { Selecting } from "./Selecting";

export const BOTH: Short = { length: 11, still: 3.6, view: { width: 627, height: 372 } };

/** PC の幅の窓と、スマホの幅の窓 */
const WIDE: Box = { x: 0.5, y: 0.5, width: 404, height: 310 };
const NARROW: Box = { x: 432, y: 30, width: 192, height: 338 };
const WIDE_CARD: Box = { x: 18, y: 84, width: 369, height: 156 };
const NARROW_CARD: Box = { x: 446, y: 120, width: 164, height: 150 };
/** それぞれの、撮る範囲 */
const [LEFT, RIGHT] = [around(WIDE_CARD, 6), around(NARROW_CARD, 6)];

/** 右の録画を始める時刻、左と右を止める時刻、初めに戻り始める時刻 */
const [BEGINS, FIRST, SECOND, END] = [1.9, 5, 6.5, BOTH.length - 0.7];
/** 棒が伸びる動きを、くり返す長さと、伸び終えた時刻 */
const [AGAIN, GROWN] = [2.4, 9];
const isDown = (t: number, at: number) => t > at - 0.2 && t < at;

/** PC の幅とスマホの幅で開いた同じページを、同時に録画する。 */
export function Both({ t }: { t: number }) {
  // 録画のボタンは文の幅で形が決まるので、測れない HTML の書き出しでは出さない。
  const isLive = useIsLive();
  const back = go(t, END, BOTH.length);
  const isFirst = t < FIRST || back > 0.5;
  const isSecond = t > BEGINS && t < SECOND;
  return (
    <>
      <Pages
        first={isFirst ? (t + 0.9) % AGAIN : GROWN}
        second={isSecond ? (t - BEGINS) % AGAIN : GROWN}
      />
      {isLive && (
        <Fade opacity={t < FIRST ? 1 : back}>
          <Recording range={LEFT} time={clock(t < FIRST ? t + 2 : 2)} isDown={isDown(t, FIRST)} />
        </Fade>
      )}
      <Fade opacity={seen(t, 0.6, BEGINS, 0.12)}>
        <Selecting range={RIGHT} at={go(t, 0.9, 1.7)} windows={[WIDE, NARROW]} />
      </Fade>
      {isSecond && <Recording range={RIGHT} time={clock(t - BEGINS)} isDown={isDown(t, SECOND)} />}
      <Kept t={t - FIRST} box={WIDE} range={LEFT} to={photoBox(202, 140, LEFT)} end={END - FIRST}>
        <Chart box={WIDE_CARD} t={GROWN} />
      </Kept>
      <Kept
        t={t - SECOND}
        box={NARROW}
        range={RIGHT}
        to={{ x: 455, y: 117, width: 146, height: (146 * RIGHT.height) / RIGHT.width }}
        end={END - SECOND}
      >
        <Chart box={NARROW_CARD} t={GROWN} />
      </Kept>
      <Hand t={t} />
    </>
  );
}

/** 同じページを、2つの幅で開いた窓 */
function Pages({ first, second }: { first: number; second: number }) {
  const { month, runs, half, river } = useCopy().story;
  const { dateOf, lengthOf } = useNotation();
  const total = lengthOf(TOTAL);
  return (
    <>
      <Pane box={WIDE} url="localhost:5173/2026/12">
        <text x={18} y={66} fontSize={17} fontWeight={700}>
          {month}
        </text>
        <text x={387} y={66} textAnchor="end" className="sub">
          {runs} ·
          <tspan dx={4} fontWeight={600} className="ink">
            {total}
          </tspan>
        </text>
        <Chart box={WIDE_CARD} t={first} />
        <text x={18} y={298} fontSize={12} className="sub">
          {dateOf(LAST)}
        </text>
        <text x={78} y={298} fontSize={12}>
          {half}
        </text>
      </Pane>
      <Pane box={NARROW} url="">
        <text x={446} y={88} fontSize={15} fontWeight={700}>
          {month}
        </text>
        <text x={446} y={106} fontSize={12} className="sub">
          {runs} · {total}
        </text>
        <Chart box={NARROW_CARD} t={second} />
        {[half, river].map((name, index) => (
          <g key={name} fontSize={12}>
            <text x={446} y={327 + index * 29}>
              {name}
            </text>
            {index === 0 && <path d="M446 337h164" className="rule" />}
          </g>
        ))}
      </Pane>
    </>
  );
}

/** 日ごとの距離のグラフ。`t` 秒のところまで、左から順に棒が伸びる。 */
function Chart({ box: { x, y, width, height }, t }: { box: Box; t: number }) {
  const { chart } = useCopy().story;
  const plot = { x: x + 14, floor: y + height - 24, height: height - 62 };
  const step = (width - 28) / LAST;
  const heightOf = (km: number) => (km / 24) * plot.height;
  return (
    <>
      <rect x={x} y={y} width={width} height={height} rx={8} className="sheet" />
      <text x={x + 14} y={y + 23} fontSize={12} fontWeight={600}>
        {chart}
      </text>
      {[0, 10, 20].map((km) => (
        <path
          key={km}
          d={`M${plot.x} ${plot.floor - heightOf(km)}h${width - 28}`}
          className="rule"
        />
      ))}
      {RUNS.map(([day, km], index) => {
        const tall = heightOf(km) * go(t, index * 0.05, index * 0.05 + 0.6);
        return (
          <rect
            key={day}
            x={plot.x + (day - 0.88) * step}
            y={plot.floor - tall}
            width={step * 0.76}
            height={tall}
            rx={1.5}
            className="run"
          />
        );
      })}
      {[1, 10, 20, LAST].map((day) => (
        <text
          key={day}
          x={plot.x + (day - 0.5) * step}
          y={plot.floor + 15}
          fontSize={10}
          textAnchor="middle"
          className="sub"
        >
          {day}
        </text>
      ))}
    </>
  );
}

/** 右の範囲を選んでから、左、右の順に停止を押しに行くカーソル */
function Hand({ t }: { t: number }) {
  const { screen } = useTexts();
  const [left, right] = [LEFT, RIGHT].map((range) => middle(stopBox(range, screen.stop)));
  const toLeft = go(t, 3.6, FIRST - 0.3);
  const toRight = go(t, FIRST + 0.3, SECOND - 0.3);
  return (
    <Fade opacity={seen(t, 2, SECOND + 0.6)}>
      <Pointer
        x={mix(mix(RIGHT.x + RIGHT.width, left.x, toLeft), right.x, toRight)}
        y={mix(mix(RIGHT.y + RIGHT.height, left.y, toLeft), right.y, toRight)}
        isDown={isDown(t, FIRST) || isDown(t, SECOND)}
      />
    </Fade>
  );
}

interface KeptProps {
  t: number;
  box: Box;
  /** 撮った範囲と、写真の場所 */
  range: Box;
  to: Box;
  end: number;
  children: ReactNode;
}

/** 撮れた動画を、カニが差し出す。 */
const Kept = ({ t, box, range, to, end, children }: KeptProps) => (
  <Fade opacity={seen(t, 0, end)}>
    <Veil box={box} />
    <g transform={`translate(0 ${mix(6, 0, go(t, -0.2, 0.35))})`}>
      <Notice photo={to} turn={snap(t, 0.35, 1.1)}>
        <Photo from={range} to={to} rx={9}>
          {children}
        </Photo>
        <PlayMark {...middle(to)} r={14} />
      </Notice>
    </g>
  </Fade>
);
