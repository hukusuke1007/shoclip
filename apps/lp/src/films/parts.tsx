import { Chart, RANGE } from "@app/tutorial/stage/Chart";
import { type Box, middle } from "@app/tutorial/stage/parts";
import type { ReactNode } from "react";

/** 絵の長さと、動かさないときに見せる時刻（秒） */
export interface Short {
  length: number;
  still: number;
}

/** 左右に並べる窓 */
export const LEFT: Box = { x: 22, y: 44, width: 250, height: 206 };
export const RIGHT: Box = { x: 292, y: 44, width: 238, height: 206 };

/** 撮ったものの、幅に対する高さ */
export const RATIO = RANGE.height / RANGE.width;

/** グラフを、`x`、`y` を真ん中にして `scale` 倍で置いたときの、撮る範囲 */
export const rangeAt = (x: number, y: number, scale: number): Box => ({
  x: x - (RANGE.width * scale) / 2,
  y: y - (RANGE.height * scale) / 2,
  width: RANGE.width * scale,
  height: RANGE.height * scale,
});

/** `from` に合わせて描いた絵を、`to` に合わせて置く。 */
export function Placed({ from, to, children }: { from: Box; to: Box; children: ReactNode }) {
  const [center, place] = [middle(from), middle(to)];
  return (
    <g
      transform={`translate(${place.x} ${place.y}) scale(${to.width / from.width}) translate(${-center.x} ${-center.y})`}
    >
      {children}
    </g>
  );
}

/** `range` に合わせて置いたグラフ */
export const PlacedChart = ({ range, t }: { range: Box; t?: number }) => (
  <Placed from={RANGE} to={range}>
    <Chart t={t} />
  </Placed>
);

export const clock = (t: number) => `0:0${Math.min(9, Math.floor(t))}`;
