import { useTexts } from "@app/texts";
import { Recording, Selection, stopBox } from "@app/tutorial/stage/capture";
import { Chart, RANGE, Veil } from "@app/tutorial/stage/Chart";
import { go, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  AppWindow,
  around,
  between,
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
import { clock, LEFT, Placed, PlacedChart, rangeAt, RATIO, RIGHT, type Short } from "./parts";

/** 画像を撮り終えて、窓を2つにし、録画を始める時刻 */
const VIDEO = 5.4;
/** 録画の場面を終えて、窓を3つに戻す時刻 */
const END = VIDEO + 10.6;
/** 窓の並びが変わる長さ */
const TILE = 0.6;

export const BOTH: Short = { length: END + TILE + 0.3, still: VIDEO + 4.6 };

/** 画像を撮るときに並べる、3つの窓 */
const THREE = [22, 195, 368].map((x): Box => ({ x, y: 44, width: 162, height: 206 }));
const PANE: Box = { x: 326, y: 80, width: 170, height: 116 };
/** 一覧を、`range` に合わせて描いたときの大きさ */
const LISTED = around(PANE, 10);

/** 左の窓のグラフと、右の窓の一覧の、撮る範囲。窓が3つのときと、2つのとき。 */
const CHART = [rangeAt(103, 138, 0.58), rangeAt(147, 138, 0.84)] as const;
const LIST = [{ x: 378, y: 87, width: 142, height: (142 * 136) / 190 }, LISTED] as const;
const TILES: Box = { x: 205, y: 97, width: 142, height: 142 * RATIO };

/** 続けて撮る画像と、撮った時刻 */
const SHOTS = [
  { box: THREE[0], range: CHART[0], at: 0.95, view: <PlacedChart range={CHART[0]} /> },
  { box: THREE[1], range: TILES, at: 2.05, view: <Tiles /> },
  { box: THREE[2], range: LIST[0], at: 3.05, view: <PlacedList range={LIST[0]} /> },
];

/** 左と右の、撮る範囲、録画を始める時刻、止める時刻 */
const FIRST = { range: CHART[1], from: 0.4, to: 6 };
const SECOND = { range: LIST[1], from: 2.9, to: 7.6 };
/** 停止を押している長さ */
const PRESS = 0.2;

/** 画像を続けて撮り、そのあと、録画している間に次の録画を始める。 */
export function Both({ t }: { t: number }) {
  const wide = go(t, VIDEO - TILE, VIDEO) - go(t, END, END + TILE);
  const left = between(CHART[0], CHART[1], wide);
  const right = between(LIST[0], LIST[1], wide);
  const reel = t - VIDEO;
  const isOn = ({ from, to }: typeof FIRST) => reel > from && reel < to;
  return (
    <>
      <Fade opacity={1 - wide}>
        <AppWindow {...THREE[1]} />
        <Tiles />
      </Fade>
      <AppWindow {...between(THREE[0], LEFT, wide)} />
      <PlacedChart range={left} t={isOn(FIRST) ? ((reel - FIRST.from) * 0.9) % 2.5 : 0} />
      <AppWindow {...between(THREE[2], RIGHT, wide)} />
      <PlacedList range={right} t={isOn(SECOND) ? reel - SECOND.from : 0} />
      <Images t={t} />
      <Videos t={reel} />
      <MenuBar
        time={isOn(FIRST) || isOn(SECOND) ? clock(reel - FIRST.from) : undefined}
        turn={snap(t, SHOTS[0].at, SHOTS[2].at + 0.8)}
      />
    </>
  );
}

/** 範囲を選ぶたびに、撮れた画像がその場に残る。 */
function Images({ t }: { t: number }) {
  return (
    <>
      {SHOTS.map(({ box, range, at, view }) => (
        <Kept key={at} t={t - at} box={box} range={range} end={VIDEO - TILE - at}>
          {view}
        </Kept>
      ))}
      {SHOTS.map(({ range, at }) => (
        <Fade key={at} opacity={seen(t, at - 0.7, at + 0.05, 0.12)}>
          <Selection range={range} at={go(t, at - 0.6, at - 0.1)} />
        </Fade>
      ))}
    </>
  );
}

function Videos({ t }: { t: number }) {
  const { screen } = useTexts();
  const isDown = ({ to }: typeof FIRST) => t > to - PRESS && t < to;
  const [left, right] = [FIRST, SECOND].map(({ range }) => middle(stopBox(range, screen.stop)));
  const toLeft = go(t, 4.8, 5.8);
  const toRight = go(t, 6.5, 7.4);
  return (
    <>
      <Fade opacity={seen(t, 1.7, SECOND.from, 0.12)}>
        <Selection range={SECOND.range} at={go(t, 2, 2.7)} />
      </Fade>
      {[FIRST, SECOND].map(
        (one) =>
          t > one.from &&
          t < one.to && (
            <Recording
              key={one.from}
              range={one.range}
              time={clock(t - one.from)}
              isDown={isDown(one)}
            />
          ),
      )}
      <Kept t={t - FIRST.to} box={LEFT} range={RANGE} end={END - VIDEO - FIRST.to} isVideo>
        <Chart t={0.6} />
      </Kept>
      <Kept t={t - SECOND.to} box={RIGHT} range={LISTED} end={END - VIDEO - SECOND.to} isVideo>
        <List t={1.4} />
      </Kept>
      <Fade opacity={seen(t, 3.6, 8.4)}>
        <Pointer
          x={mix(mix(476, left.x, toLeft), right.x, toRight)}
          y={mix(mix(166, left.y, toLeft), right.y, toRight)}
          isDown={isDown(FIRST) || isDown(SECOND)}
        />
      </Fade>
    </>
  );
}

interface KeptProps {
  t: number;
  box: Box;
  range: Box;
  end: number;
  isVideo?: boolean;
  children: ReactNode;
}

/** 撮ったものを、カニが差し出す。 */
function Kept({ t, box, range, end, isVideo = false, children }: KeptProps) {
  const { x } = middle(box);
  // 画像は、3つ並べても窓に収まる大きさにする。
  const scale = isVideo ? 1 : 0.78;
  const held = photoBox(x, 144, RANGE);
  const rise = mix(6, 0, go(t, -0.2, 0.35));
  return (
    <Fade opacity={seen(t, 0, end)}>
      <Veil box={box} />
      <g transform={`translate(${x} ${144 + rise}) scale(${scale}) translate(${-x} -144)`}>
        <Notice photo={held} turn={snap(t, 0.35, 1.1)}>
          {/* どれも、同じ形の写真にする。 */}
          <Photo from={{ ...range, height: range.width * RATIO }} to={held} rx={9}>
            {children}
          </Photo>
          {isVideo && <PlayMark {...middle(held)} r={14} />}
        </Notice>
      </g>
    </Fade>
  );
}

/** 絵の付いた品を並べた画面 */
function Tiles() {
  return [0, 1, 2, 3, 4, 5].map((index) => {
    const x = TILES.x + 10 + (index % 3) * 43;
    const y = TILES.y + 9 + Math.floor(index / 3) * 35;
    return (
      <g key={index}>
        <rect x={x} y={y} width={36} height={20} rx={4} fill="var(--off)" />
        <path className="line" d={`M${x + 2} ${y + 27}h${index % 2 === 0 ? 24 : 16}`} />
      </g>
    );
  });
}

/** `range` に合わせて置いた一覧 */
function PlacedList({ range, t = 0 }: { range: Box; t?: number }) {
  return (
    <Placed from={LISTED} to={range}>
      <List t={t} />
    </Placed>
  );
}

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
