import { go, mix, seen } from "@app/tutorial/stage/motion";
import { type Box, Fade } from "@app/tutorial/stage/parts";
import { useId } from "react";
import { useCopy } from "../copy";
import { Pane } from "./Pane";
import { DISTANCES, LAST, spent, TOTAL, useNotation } from "./runs";

export const PAGE: Box = { x: 540, y: 0.5, width: 580, height: 464 };
const LEFT = PAGE.x + 32;
const RIGHT = PAGE.x + PAGE.width - 32;
/** 中を囲む線の左端と幅 */
const [EDGE, WIDE] = [LEFT - 16, RIGHT - LEFT + 32];
/** 記録が一覧に入る時刻 */
const SAVED = 7;

/** テストが、記録を1つ足していくページ。距離を入れずに保存して叱られ、入れ直すと、一覧と合計に入る。 */
export function Adding({ t }: { t: number }) {
  const { story, add } = useCopy();
  const { lengthOf } = useNotation();
  const grow = go(t, SAVED, SAVED + 0.4);
  const last = DISTANCES.get(LAST) ?? 0;
  return (
    <Pane box={PAGE} url="localhost:5173/2026/12">
      <text x={LEFT} y={76} fontSize={20} fontWeight={700}>
        {story.month}
      </text>
      <Fade opacity={seen(t, 7.7, 8.7)}>
        <rect x={RIGHT - 164} y={56} width={176} height={30} rx={7} className="found" />
      </Fade>
      <text x={RIGHT} y={76} fontSize={13.5} textAnchor="end" className="sub">
        {t < SAVED ? add.before : story.runs} ·
        <tspan dx={5} fontWeight={600} className="ink">
          {lengthOf(Number((TOTAL - last * (1 - grow)).toFixed(1)))}
        </tspan>
      </text>
      <Fields t={t} />
      <Records t={t} grow={grow} />
    </Pane>
  );
}

function Fields({ t }: { t: number }) {
  const { story, add } = useCopy();
  const { point } = story;
  const isMissing = t > 3.4 && t < 4.4;
  const isPressed = (t > 3.2 && t < 3.4) || (t > 6.75 && t < SAVED);
  const fields = [
    { label: add.distance, value: `21${point}1`, from: 4.4, x: LEFT, width: 96 },
    { label: add.time, value: spent(21.1), from: 5.1, x: LEFT + 108, width: 96 },
    { label: add.note, value: story.half, from: 5.8, x: LEFT + 216, width: 208 },
  ];
  return (
    <>
      <rect x={EDGE} y={100} width={WIDE} height={94} rx={10} className="sheet" />
      {fields.map(({ label, value, from, x, width }, index) => {
        const isOn = t > from && t < from + 0.65;
        const isWrong = index === 0 && isMissing;
        const typed = value.slice(0, Math.round(value.length * go(t, from, from + 0.6)));
        return (
          <g key={label}>
            <text x={x} y={126} fontSize={12} className="sub">
              {label}
            </text>
            <rect
              x={x}
              y={134}
              width={width}
              height={32}
              rx={6}
              className={isWrong ? "slot is-wrong" : isOn ? "slot is-on" : "slot"}
            />
            <text x={x + 10} y={154.5}>
              {t < SAVED ? typed : ""}
            </text>
          </g>
        );
      })}
      <text x={LEFT + 86} y={154.5} textAnchor="end" className="sub">
        km
      </text>
      {isMissing && (
        <text x={LEFT} y={184} fontSize={12} className="wrong">
          {add.missing}
        </text>
      )}
      <g opacity={isPressed ? 0.75 : 1}>
        <rect x={RIGHT - 80} y={134} width={80} height={32} rx={6} className="save" />
        <text x={RIGHT - 40} y={154.5} fontWeight={600} textAnchor="middle" className="on-save">
          {add.save}
        </text>
      </g>
    </>
  );
}

/** 新しい順の記録。保存すると、いちばん上に1つ入る。 */
function Records({ t, grow }: { t: number; grow: number }) {
  const id = useId();
  const { story, add } = useCopy();
  const { dateOf, lengthOf } = useNotation();
  const rows: [number, string][] = [
    [LAST, story.half],
    [29, story.river],
    [26, story.park],
    [25, add.night],
    [23, add.rain],
    [21, add.hills],
  ];
  return (
    <>
      <clipPath id={id}>
        <rect x={EDGE} y={204} width={WIDE} height={256} />
      </clipPath>
      <g clipPath={`url(#${id})`}>
        <Fade opacity={grow * (1 - go(t, 8.2, 8.9))}>
          <rect x={EDGE} y={210} width={WIDE} height={36} rx={7} className="found" />
        </Fade>
        {rows.map(([day, name], index) => {
          const km = DISTANCES.get(day) ?? 0;
          const y = 233 + index * 40 - mix(40, 0, grow);
          return (
            <Fade key={day} opacity={index === 0 ? grow : 1}>
              {index > 0 && (
                <path
                  d={`M${LEFT} ${y - 25}h${RIGHT - LEFT}`}
                  className="rule"
                  opacity={index === 1 ? grow : 1}
                />
              )}
              <text x={LEFT} y={y} className="sub">
                {dateOf(day)}
              </text>
              <text x={LEFT + 68} y={y}>
                {name}
              </text>
              <text x={RIGHT - 88} y={y} textAnchor="end" fontWeight={600}>
                {lengthOf(km)}
              </text>
              <text x={RIGHT} y={y} textAnchor="end" className="sub">
                {spent(km)}
              </text>
            </Fade>
          );
        })}
      </g>
    </>
  );
}
