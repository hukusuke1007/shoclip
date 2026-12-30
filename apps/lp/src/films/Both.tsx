import { useTexts } from "@app/texts";
import { Recording, Selection, stopBox } from "@app/tutorial/stage/capture";
import { Chart, RANGE, Veil } from "@app/tutorial/stage/Chart";
import { go, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  AppWindow,
  type Box,
  Fade,
  MenuBar,
  middle,
  Notice,
  Photo,
  photoBox,
  PlayMark,
  Pointer,
} from "@app/tutorial/stage/parts";
import { type ReactNode, useId } from "react";
import { clock, LEFT, PlacedChart, rangeAt, RATIO, RIGHT, type Short } from "./parts";

export const BOTH: Short = { length: 12, still: 4.6 };

/** 左と右の、撮る範囲、録画を始める時刻、止める時刻 */
const FIRST = { range: rangeAt(147, 138, 0.84), from: 0.4, to: 6 };
const SECOND = { range: { x: 316, y: 70, width: 190, height: 136 }, from: 2.9, to: 7.6 };
/** 停止を押している長さ */
const PRESS = 0.2;

/** 録画している間に、次の録画を始める。 */
export function Both({ t }: { t: number }) {
  const { screen } = useTexts();
  const isOn = ({ from, to }: typeof FIRST) => t > from && t < to;
  const isDown = ({ to }: typeof FIRST) => t > to - PRESS && t < to;
  const [left, right] = [FIRST, SECOND].map(({ range }) => middle(stopBox(range, screen.stop)));
  const toLeft = go(t, 4.8, 5.8);
  const toRight = go(t, 6.5, 7.4);
  return (
    <>
      <AppWindow {...LEFT} />
      <PlacedChart range={FIRST.range} t={isOn(FIRST) ? ((t - FIRST.from) * 0.9) % 2.5 : 0} />
      <AppWindow {...RIGHT} />
      <List t={isOn(SECOND) ? t - SECOND.from : 0} />
      <Fade opacity={seen(t, 1.7, SECOND.from, 0.12)}>
        <Selection range={SECOND.range} at={go(t, 2, 2.7)} />
      </Fade>
      {[FIRST, SECOND].map(
        (one) =>
          isOn(one) && (
            <Recording
              key={one.from}
              range={one.range}
              time={clock(t - one.from)}
              isDown={isDown(one)}
            />
          ),
      )}
      <Kept t={t - FIRST.to} box={LEFT} range={RANGE} end={BOTH.length - FIRST.to}>
        <Chart t={0.6} />
      </Kept>
      <Kept t={t - SECOND.to} box={RIGHT} range={SECOND.range} end={BOTH.length - SECOND.to}>
        <List t={1.4} />
      </Kept>
      <Fade opacity={seen(t, 3.6, 8.4)}>
        <Pointer
          x={mix(mix(476, left.x, toLeft), right.x, toRight)}
          y={mix(mix(166, left.y, toLeft), right.y, toRight)}
          isDown={isDown(FIRST) || isDown(SECOND)}
        />
      </Fade>
      <MenuBar time={isOn(FIRST) || isOn(SECOND) ? clock(t - FIRST.from) : undefined} />
    </>
  );
}

interface KeptProps {
  t: number;
  box: Box;
  range: Box;
  end: number;
  children: ReactNode;
}

/** 止めた録画を、カニが差し出す。 */
function Kept({ t, box, range, end, children }: KeptProps) {
  const held = photoBox(middle(box).x, 144, RANGE);
  return (
    <Fade opacity={seen(t, 0, end - 0.3)}>
      <Veil box={box} />
      <g transform={`translate(0 ${mix(6, 0, go(t, -0.2, 0.35))})`}>
        <Notice photo={held} turn={snap(t, 0.35, 1.1)}>
          {/* どちらも、同じ形の写真にする。 */}
          <Photo from={{ ...range, height: range.width * RATIO }} to={held} rx={9}>
            {children}
          </Photo>
          <PlayMark {...middle(held)} r={14} />
        </Notice>
      </g>
    </Fade>
  );
}

const PANE = { x: 326, y: 80, width: 170, height: 116 };

/** 上へ流れていく一覧 */
function List({ t }: { t: number }) {
  const id = useId();
  const { x, y } = PANE;
  const moved = (t * 22) % 28;
  return (
    <>
      <clipPath id={id}>
        <rect {...PANE} rx={7} />
      </clipPath>
      <rect {...PANE} rx={7} fill="var(--side)" stroke="var(--line)" />
      <g clipPath={`url(#${id})`}>
        {[0, 1, 2, 3, 4].map((row) => {
          const top = y + 10 + row * 28 - moved;
          return (
            <g key={row}>
              <circle cx={x + 20} cy={top + 9} r={8} fill="var(--off)" />
              <path className="line" d={`M${x + 38} ${top + 5}h92M${x + 38} ${top + 14}h56`} />
            </g>
          );
        })}
      </g>
    </>
  );
}
