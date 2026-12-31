import { Recording } from "@app/tutorial/stage/capture";
import { go, mix, seen } from "@app/tutorial/stage/motion";
import { between, type Box, Fade, Photo } from "@app/tutorial/stage/parts";
import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { useOs } from "../os";
import { PAGE, Tested } from "./Tested";
import { Pane } from "./Pane";
import { clock, type Short } from "./parts";

export const PROOF: Short = {
  length: 17,
  still: 12.6,
  view: { width: 1122, height: 552, crop: 590 },
};

const TERMINAL: Box = { x: 0.5, y: 0.5, width: 506, height: 464 };
/** 保存した動画を開いた窓と、その中の動画 */
const PLAYER: Box = { x: 268, y: 248, width: 340, height: 302 };
const VIDEO: Box = {
  ...PLAYER,
  y: PLAYER.y + 30,
  height: (PLAYER.width * PAGE.height) / PAGE.width,
};
/** 録画の始まりと終わり、動画を見せ始める時刻、初めに戻り始める時刻 */
const [RUNS, STOPS, PLAYS, END] = [2.6, 9.1, 10.6, PROOF.length - 0.5];

/** テストの間だけ録画し、残った動画を開いて、自分の目で確かめる。 */
export function Proof({ t }: { t: number }) {
  const { terminal } = useCopy().tests;
  const back = go(t, END, PROOF.length);
  // 狭い画面では、ターミナル、録画しているページ、残った動画の順に映す。
  const toPage = go(t, RUNS - 0.4, RUNS + 0.3);
  const toVideo = go(t, STOPS + 0.4, STOPS + 1.2);
  const pan = mix(mix(mix(273, -269, toPage), 122, toVideo), 273, back);
  return (
    <g className="pan" style={{ "--pan": `${pan}px` }}>
      <g className="agent">
        <Pane box={TERMINAL} title={terminal}>
          <Fade opacity={seen(t, -1, END, 0.4)}>
            <Lines t={t} />
          </Fade>
        </Pane>
      </g>
      <Tested t={t < END ? Math.min(t, STOPS) : 0} />
      {t > RUNS && t < STOPS && <Recording range={PAGE} time={clock(t - RUNS)} isDown={false} />}
      <Fade opacity={seen(t, STOPS + 0.55, END, 0.15)}>
        <Player t={t} />
      </Fade>
    </g>
  );
}

/** ターミナルに打ったコマンドと、出た文。`shoclip` の文は、本物と同じ。 */
function Lines({ t }: { t: number }) {
  const { news, tests: words } = useCopy();
  const { hasWindows, target } = useOs();
  const place = hasWindows ? `--window "${news.title}"` : target;
  const second = "    -o after.mp4 -- pnpm test:e2e";
  const tests: [string, number][] = [
    [`1 toasts.spec.ts:6 › ${words.stacks} (1.4s)`, 4.5],
    [`2 toasts.spec.ts:15 › ${words.closes} (1.8s)`, 6.4],
    [`3 toasts.spec.ts:24 › ${words.clears} (1.2s)`, 8.3],
  ];
  return (
    <>
      <Code y={62}>{`$ shoclip record ${place} \\`}</Code>
      <Code y={83}>{second.slice(0, Math.round(second.length * go(t, 0.5, 2)))}</Code>
      <Fade opacity={seen(t, RUNS + 0.2, Infinity)}>
        <Code y={116}>Running 3 tests using 1 worker</Code>
      </Fade>
      {tests.map(([line, at], index) => (
        <Fade key={line} opacity={seen(t, at, Infinity)}>
          <Code y={144 + index * 21}>
            <tspan className="plus">{"  ✓  "}</tspan>
            {line}
          </Code>
        </Fade>
      ))}
      <Fade opacity={seen(t, 8.8, Infinity)}>
        <Code y={213}>
          <tspan className="plus">{"  3 passed"}</tspan> (5.1s)
        </Code>
      </Fade>
      <Fade opacity={seen(t, STOPS + 0.3, Infinity)}>
        <Code y={236}>shoclip: Saved the recording to after.mp4</Code>
      </Fade>
    </>
  );
}

const Code = ({ y, children }: { y: number; children: ReactNode }) => (
  <text x={TERMINAL.x + 20} y={y} fontSize={12.5} className="code">
    {children}
  </text>
);

/** 録画したページが縮んで、動画を開いた窓になり、初めから流れる。 */
function Player({ t }: { t: number }) {
  const open = go(t, STOPS + 0.6, STOPS + 1.3);
  const time = t < PLAYS ? RUNS : Math.min(STOPS, RUNS + (t - PLAYS) * 1.3);
  const bottom = VIDEO.y + VIDEO.height;
  const track = VIDEO.width - 82;
  return (
    <>
      <g className="agent" opacity={open}>
        <Pane box={PLAYER} title="after.mp4" />
      </g>
      <Photo from={PAGE} to={between(PAGE, VIDEO, open)} rx={mix(11, 0, open)}>
        {/* 縮む間は、後ろのページと同じ、録画の終わりを見せる。 */}
        <Tested t={open < 1 ? STOPS : time} />
      </Photo>
      <g opacity={open} className="player">
        <rect x={VIDEO.x} y={bottom - 22} width={VIDEO.width} height={22} className="film" />
        <path d={`M${VIDEO.x + 12} ${bottom - 16}v10l8-5z`} />
        <rect x={VIDEO.x + 30} y={bottom - 12.5} width={track} height={3} rx={1.5} opacity={0.35} />
        <rect
          x={VIDEO.x + 30}
          y={bottom - 12.5}
          width={(track * (time - RUNS)) / (STOPS - RUNS)}
          height={3}
          rx={1.5}
        />
        <text x={VIDEO.x + VIDEO.width - 12} y={bottom - 7} fontSize={11} textAnchor="end">
          {clock(time - RUNS)}
        </text>
      </g>
    </>
  );
}
