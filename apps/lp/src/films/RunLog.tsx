import { mix } from "@app/tutorial/stage/motion";
import { around, type Box } from "@app/tutorial/stage/parts";
import { memo, useId } from "react";
import { useCopy } from "../copy";
import { Lights, Window } from "./Pane";
import { DISTANCES, LAST, RUNS, spent, TOTAL, useNotation } from "./runs";

/** 先頭の絵で撮る画面。開発中の、ランニングの記録。数字は見本。 */
const BROWSER: Box = { x: 0.5, y: 0.5, width: 728, height: 476 };
const CARD: Box = { x: 32, y: 104, width: 664, height: 246 };
/** 撮る範囲。グラフのカードより、少し大きい。 */
export const RANGE = around(CARD, 8);

const PLOT: Box = { x: CARD.x + 44, y: CARD.y + 58, width: CARD.width - 112, height: 150 };
const STEP = PLOT.width / LAST;
const FLOOR = PLOT.y + PLOT.height;
const heightOf = (km: number) => (km / 24) * PLOT.height;
const middleOf = (day: number) => PLOT.x + (day - 0.5) * STEP;
/** 棒の上の端 */
const topOf = (day: number) => FLOOR - heightOf(DISTANCES.get(day) ?? 0);
/** 棒を指すカーソルの場所 */
export const spotOf = (day: number) => ({ x: middleOf(day), y: topOf(day) + 26 });

interface RunChartProps {
  /** 指している日。なければ、吹き出しを出さない */
  day?: number;
  /** 吹き出しを左へ移した割合。0 なら、右の端で切れる */
  fixed?: number;
}

/** 日ごとの距離のグラフ。棒が多いので、指す日が変わったときだけ描き直す。 */
export const RunChart = memo(({ day, fixed = 0 }: RunChartProps) => {
  const { chart } = useCopy().story;
  const id = useId();
  return (
    <g className="log">
      <clipPath id={id}>
        <rect {...CARD} rx={10} />
      </clipPath>
      <rect {...CARD} rx={10} className="sheet" />
      <g clipPath={`url(#${id})`}>
        <text x={CARD.x + 18} y={CARD.y + 30} fontSize={14} fontWeight={600}>
          {chart}
        </text>
        <text x={CARD.x + CARD.width - 16} y={CARD.y + 30} textAnchor="end" className="sub">
          km
        </text>
        {[0, 10, 20].map((km) => (
          <g key={km}>
            <path d={`M${PLOT.x} ${FLOOR - heightOf(km)}h${PLOT.width}`} className="rule" />
            <text
              x={PLOT.x - 10}
              y={FLOOR - heightOf(km) + 4}
              fontSize={11}
              textAnchor="end"
              className="sub"
            >
              {km}
            </text>
          </g>
        ))}
        {RUNS.map(([date, km]) => (
          <rect
            key={date}
            x={middleOf(date) - STEP * 0.32}
            y={topOf(date)}
            width={STEP * 0.64}
            height={heightOf(km)}
            rx={2}
            className={date === day ? "run is-on" : "run"}
          />
        ))}
        {[1, 5, 10, 15, 20, 25, 31].map((date) => (
          <text
            key={date}
            x={middleOf(date)}
            y={FLOOR + 20}
            fontSize={11}
            textAnchor="middle"
            className="sub"
          >
            {date}
          </text>
        ))}
        {day && <Tip day={day} fixed={fixed} />}
      </g>
    </g>
  );
});

const TIP = { width: 138, height: 50 };

/** 指した日の吹き出し。直す前は、いつも右に出る。 */
function Tip({ day, fixed }: { day: number; fixed: number }) {
  const { dateOf, lengthOf } = useNotation();
  const x = middleOf(day) + mix(14, -TIP.width - 14, fixed);
  const y = Math.max(CARD.y + 44, topOf(day) - 6);
  const km = DISTANCES.get(day) ?? 0;
  return (
    <g className="tip">
      <rect x={x} y={y} {...TIP} rx={7} />
      <text x={x + 12} y={y + 20}>
        {dateOf(day)}
        <tspan dx={8} fontWeight={700}>
          {lengthOf(km)}
        </tspan>
      </text>
      <text x={x + 12} y={y + 38} opacity={0.72}>
        {spent(km)} · 5:20/km
      </text>
    </g>
  );
}

/** 開発中のページを開いたブラウザー */
export const Browser = memo(() => {
  const { story } = useCopy();
  const { dateOf, lengthOf } = useNotation();
  const { x, y, width } = BROWSER;
  const right = CARD.x + CARD.width;
  const rows: [number, string][] = [
    [31, story.half],
    [29, story.river],
    [26, story.park],
  ];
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
        localhost:5173/2026/12
      </text>
      <text x={CARD.x} y={80} fontSize={22} fontWeight={700}>
        {story.month}
      </text>
      <text x={right} y={80} fontSize={14} textAnchor="end" className="sub">
        {story.runs} ·
        <tspan dx={5} fontWeight={600} className="ink">
          {lengthOf(TOTAL)}
        </tspan>
      </text>
      {rows.map(([day, name], index) => {
        const base = 388 + index * 34;
        const km = DISTANCES.get(day) ?? 0;
        return (
          <g key={day} fontSize={13}>
            {index > 0 && <path d={`M${CARD.x} ${base - 22}h${CARD.width}`} className="rule" />}
            <text x={CARD.x} y={base} className="sub">
              {dateOf(day)}
            </text>
            <text x={CARD.x + 96} y={base}>
              {name}
            </text>
            <text x={right - 96} y={base} textAnchor="end" fontWeight={600}>
              {lengthOf(km)}
            </text>
            <text x={right} y={base} textAnchor="end" className="sub">
              {spent(km)}
            </text>
          </g>
        );
      })}
      <rect {...BROWSER} rx={11} className="edge" />
    </>
  );
});
