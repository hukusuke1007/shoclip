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
import { Selecting } from "./Selecting";
import { KINDS, Switches, TALL, Toast } from "./Toast";

export const BOTH: Short = { length: 11, still: 3.6, view: { width: 627, height: 372 } };

/** PC の幅の窓と、スマホの幅の窓 */
const WIDE: Box = { x: 0.5, y: 0.5, width: 392, height: 310 };
const NARROW: Box = { x: 416, y: 30, width: 208, height: 338 };
const WIDE_CARD: Box = { x: 18, y: 80, width: 357, height: 190 };
const NARROW_CARD: Box = { x: 430, y: 100, width: 180, height: 190 };
/** それぞれの、撮る範囲 */
const [LEFT, RIGHT] = [around(WIDE_CARD, 6), around(NARROW_CARD, 6)];

/** 右の録画を始める時刻、左と右を止める時刻、初めに戻り始める時刻 */
const [BEGINS, FIRST, SECOND, END] = [1.9, 5, 6.5, BOTH.length - 0.7];
/** 通知が届く動きを、くり返す長さと、届き終えた時刻 */
const [AGAIN, CAME] = [2.4, 1.6];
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
        first={isFirst ? (t + 0.9) % AGAIN : CAME}
        second={isSecond ? (t - BEGINS) % AGAIN : CAME}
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
      <Kept t={t - FIRST} box={WIDE} range={LEFT} to={photoBox(196, 138, LEFT)} end={END - FIRST}>
        <Arriving box={WIDE_CARD} t={CAME} />
      </Kept>
      <Kept
        t={t - SECOND}
        box={NARROW}
        range={RIGHT}
        to={{ x: 449, y: 108, width: 142, height: (142 * RIGHT.height) / RIGHT.width }}
        end={END - SECOND}
      >
        <Arriving box={NARROW_CARD} t={CAME} isNarrow />
      </Kept>
      <Hand t={t} />
    </>
  );
}

/** 同じページを、2つの幅で開いた窓 */
function Pages({ first, second }: { first: number; second: number }) {
  const { title } = useCopy().news;
  return (
    <>
      <Pane box={WIDE} url="localhost:5173/notifications">
        <text x={18} y={65} fontSize={17} fontWeight={700}>
          {title}
        </text>
        <Arriving box={WIDE_CARD} t={first} />
      </Pane>
      <Pane box={NARROW} url="">
        <text x={430} y={86} fontSize={15} fontWeight={700}>
          {title}
        </text>
        <Arriving box={NARROW_CARD} t={second} isNarrow />
        <Switches x={430} y={345} width={180} step={29} count={1} scale={0.78} />
      </Pane>
    </>
  );
}

interface ArrivingProps {
  box: Box;
  t: number;
  /** スマホの幅か。通知が、横ではなく上から出る */
  isNarrow?: boolean;
}

/** 通知が続けて届く所。PC の幅では右に並び、スマホの幅では幅いっぱいに出る。 */
function Arriving({ box: { x, y, width, height }, t, isNarrow = false }: ArrivingProps) {
  const scale = 0.72;
  const side = isNarrow ? 0 : 118;
  const leave = t === CAME ? 0 : go(t, AGAIN - 0.35, AGAIN - 0.1);
  return (
    <>
      <rect x={x} y={y} width={width} height={height} className="paper" />
      {!isNarrow && <Switches x={x} y={y + 22} width={104} step={38} scale={0.68} />}
      <rect x={x + side} y={y} width={width - side} height={height} rx={8} className="bar" />
      {KINDS.map((kind, index) => {
        const come = go(t, 0.15 + index * 0.4, 0.5 + index * 0.4);
        const off = 1 - come;
        return (
          <Toast
            key={kind}
            kind={kind}
            x={x + side + 7 + (isNarrow ? 0 : off * 40)}
            y={y + 7 + index * (TALL * scale + 4) - (isNarrow ? off * 22 : 0)}
            width={width - side - 14}
            scale={scale}
            opacity={come - leave}
            isPlain={isNarrow}
          />
        );
      })}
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
