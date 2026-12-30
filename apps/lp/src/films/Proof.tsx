import { CHECK } from "@app/marks";
import { Recording } from "@app/tutorial/stage/capture";
import { go, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  AppWindow,
  between,
  type Box,
  Fade,
  Mark,
  MenuBar,
  middle,
  Photo,
  PlayMark,
} from "@app/tutorial/stage/parts";
import { useOs } from "../os";
import { clock, type Short } from "./parts";

export const PROOF: Short = { length: 12, still: 10 };
/** 録画している間 */
const [RUNS, STOPS] = [2.9, 7.6];
/** 初めに戻る前に、打った文と動画が消える時刻 */
const END = PROOF.length - 0.3;

const TERMINAL: Box = { x: 22, y: 44, width: 262, height: 206 };
const PAGE: Box = { x: 302, y: 44, width: 228, height: 206 };
const FORM: Box = { x: 328, y: 78, width: 176, height: 126 };
const RANGE: Box = { x: 318, y: 70, width: 196, height: 142 };
/** 端末に出る動画 */
const SMALL: Box = { x: 54, y: 180, width: 84, height: (84 * RANGE.height) / RANGE.width };

/** 通ったテストと、その時刻 */
const STEPS: [string, number][] = [
  ["fills in the name", 4.1],
  ["fills in the email", 5.3],
  ["sends the form", 6.7],
];

/** コマンドが動いている間だけ録画し、動画のファイルを残す。 */
export function Proof({ t }: { t: number }) {
  const { target } = useOs();
  const isOn = t > RUNS && t < STOPS;
  const time = clock(t - RUNS);
  const fly = go(t, STOPS + 0.1, STOPS + 0.9);
  const video = between(RANGE, SMALL, fly);
  return (
    <>
      <AppWindow {...TERMINAL} />
      <path className="prompt" d="M37 80.5l4 4-4 4" />
      <Fade opacity={seen(t, -1, END)}>
        <Code y={88} at={go(t, 0.3, 1.5)}>
          {`shoclip record ${target} \\`}
        </Code>
        <Code y={102} at={go(t, 1.5, 2.6)}>
          {"  -o after.mp4 -- pnpm test:e2e"}
        </Code>
      </Fade>
      {STEPS.map(([step, at], index) => (
        <Fade key={step} opacity={seen(t, at, END)}>
          <Mark path={CHECK} x={51} y={113 + index * 16} size={10} />
          <Code x={66} y={122 + index * 16}>
            {step}
          </Code>
        </Fade>
      ))}
      <Fade opacity={seen(t, STOPS + 0.2, END)}>
        <Code y={172}>after.mp4</Code>
      </Fade>
      <AppWindow {...PAGE} />
      <Form t={t} />
      {isOn && <Recording range={RANGE} time={time} isDown={false} />}
      <Fade opacity={seen(t, STOPS + 0.1, END, 0.1)}>
        <Photo from={RANGE} to={video} rx={4}>
          <Form t={STOPS} />
        </Photo>
        <PlayMark {...middle(video)} r={mix(14, 9, fly)} />
      </Fade>
      <MenuBar time={isOn ? time : undefined} turn={snap(t, STOPS, STOPS + 0.9)} />
    </>
  );
}

interface CodeProps {
  x?: number;
  y: number;
  /** 打ち終えた割合 */
  at?: number;
  children: string;
}

/** 端末の1行 */
const Code = ({ x = 52, y, at = 1, children }: CodeProps) => (
  <text x={x} y={y} fontSize={10} className="code">
    {children.slice(0, Math.round(children.length * at))}
  </text>
);

/** テストが入力していくフォーム */
function Form({ t }: { t: number }) {
  const { x, y, width } = FORM;
  const box = { x: x + 12, width: width - 24, height: 26, rx: 4 };
  const kept = seen(t, -1, END);
  const sent = go(t, 6.5, 6.9) * kept;
  const fields = [
    { y: y + 12, from: RUNS, length: 62 },
    { y: y + 46, from: STEPS[0][1], length: 96 },
  ];
  return (
    <>
      <rect {...FORM} rx={7} fill="var(--side)" stroke="var(--line)" />
      {fields.map(({ y: top, from, length }) => {
        const isActive = t > from && t < from + 1.2;
        return (
          <g key={from}>
            <rect
              {...box}
              y={top}
              fill="var(--panel)"
              stroke={isActive ? "var(--wait)" : "var(--off)"}
              strokeWidth={isActive ? 2 : 1}
            />
            <Fade opacity={t > from + 0.2 ? kept : 0}>
              <path
                className="line"
                d={`M${x + 21} ${top + 13}h${length * go(t, from + 0.2, from + 1.1)}`}
              />
            </Fade>
          </g>
        );
      })}
      <rect {...box} y={y + 82} fill={t > 6.2 && t < 6.45 ? "var(--ink)" : "var(--sub)"} />
      <Fade opacity={1 - sent}>
        <path className="line" d={`M${x + width / 2 - 14} ${y + 95}h28`} />
      </Fade>
      <Fade opacity={sent}>
        <g color="var(--panel)">
          <Mark path={CHECK} x={x + width / 2 - 8} y={y + 87} size={16} />
        </g>
      </Fade>
    </>
  );
}
