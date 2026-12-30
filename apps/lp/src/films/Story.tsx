import { useTexts } from "@app/texts";
import { AgentWindow, Line } from "@app/tutorial/stage/agent";
import { Corners } from "@app/tutorial/stage/capture";
import { Chart, RANGE } from "@app/tutorial/stage/Chart";
import { Give, REST } from "@app/tutorial/stage/Give";
import { type Film, go, isBlinkOn, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  AppWindow,
  between,
  type Box,
  Fade,
  MenuBar,
  middle,
  Photo,
  PlayMark,
  Pointer,
  WIDTH,
} from "@app/tutorial/stage/parts";
import { SHOOT, Shoot } from "@app/tutorial/stage/Shoot";
import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { useOs } from "../os";
import { PlacedChart, RATIO } from "./parts";

declare module "react" {
  interface CSSProperties {
    /** 絵の中の、棒や線の色 */
    "--off"?: string;
  }
}

const [, video, give] = SHOOT.cuts;
/** 頼みごとを送る時刻 */
const SENT = give.at + 5.5;
/** 送ってからの時刻。直し始める、色が変わる、撮り始める、写真が飛ぶ、答える、初めの絵へ戻る */
const [EDITS, TURNS, SHOOTS, FLIES, ANSWERS, BACK, END] = [1.4, 2, 3.4, 4.3, 5.6, 8.6, 9.6];

/** 先頭の絵。使い方の1枚目の「渡す」までに、エージェントが直して撮って確かめる場面をつなぐ。 */
export const STORY: Film = {
  length: SENT + END,
  cuts: [SHOOT.cuts[0], video, { at: give.at, still: give.at + 5 }, { at: SENT, still: SENT + 7 }],
};

export function Story({ t }: { t: number }) {
  const keys = useOs();
  if (t < give.at) return <Shoot t={t} image={keys.image} video={keys.video} />;
  if (t >= SENT) return <Check t={t - SENT} />;
  return (
    <>
      <Shoot t={0} image={keys.image} video={keys.video} />
      <Give t={t - give.at} next={Infinity} end={Infinity} />
      <MenuBar />
    </>
  );
}

const AGENT: Box = { x: 22, y: 44, width: 250, height: 206 };
/** 入力欄。送ると、1行の高さに戻る */
const OPEN: Box = { x: 36, y: 162, width: 222, height: 74 };
const SHUT: Box = { x: 36, y: 214, width: 222, height: 24 };
/** 送った頼みごと */
const BUBBLE: Box = { x: 36, y: 72, width: 222, height: 34 };
/** 入力欄の写真、送った後の写真、エージェントが撮った写真 */
const HELD: Box = { x: 46, y: 172, width: 62, height: 62 * RATIO };
const GIVEN: Box = { x: 42, y: 77, width: 42, height: 42 * RATIO };
const SHOT: Box = { x: 57, y: 147, width: 72, height: 72 * RATIO };

/** アプリの窓と、撮る範囲。初めの大きさと、エージェントの隣に並ぶ大きさ */
const WIDE: Box = { x: 44, y: 42, width: 464, height: 250 };
const ASIDE: Box = { x: 292, y: 44, width: 238, height: 206 };
const NEAR: Box = {
  x: middle(ASIDE).x - (RANGE.width * 0.88) / 2,
  y: 152 - (RANGE.height * 0.88) / 2,
  width: RANGE.width * 0.88,
  height: RANGE.height * 0.88,
};

/** 頼まれたエージェントが、グラフを青に変え、自分で撮って確かめる。終わると、初めの絵に戻る。 */
function Check({ t }: { t: number }) {
  const back = go(t, BACK, END);
  const app = between(ASIDE, WIDE, back);
  const range = between(NEAR, RANGE, back);
  const fly = go(t, FLIES, FLIES + 0.8);
  return (
    <>
      <g transform={`translate(${mix(WIDTH - ASIDE.x + 8, 0, go(t, 0.35, 1.2))} 0)`}>
        <AppWindow {...app} />
        <Fade opacity={back}>
          <AppWindow {...app} hasSide />
        </Fade>
        <Blue at={seen(t, TURNS, BACK + 0.7, 0.7)}>
          <PlacedChart range={range} />
        </Blue>
      </g>
      <g transform={`translate(${mix(0, -AGENT.x - AGENT.width - 8, back)} 0)`}>
        <Talk t={t} />
      </g>
      <Fade opacity={seen(t, SHOOTS + 0.3, FLIES + 0.1, 0.15)}>
        <Corners {...range} />
      </Fade>
      {fly > 0 && fly < 1 && <Taken to={between(range, SHOT, fly)} />}
      <Fade opacity={seen(t, -1, 0.5, 0.35)}>
        <Pointer {...REST} isDown={false} />
      </Fade>
      <MenuBar turn={snap(t, SHOOTS + 0.3, FLIES + 0.8)} />
    </>
  );
}

/** グラフの棒の色を、灰色から青へ変える。 */
function Blue({ at, children }: { at: number; children: ReactNode }) {
  const color = `color-mix(in oklab, var(--blue) ${Math.round(at * 100)}%, var(--gray))`;
  return <g style={{ "--off": color }}>{children}</g>;
}

/** エージェントが撮った写真 */
const Taken = ({ to }: { to: Box }) => (
  <Photo from={RANGE} to={to} rx={4}>
    <Blue at={1}>
      <Chart />
    </Blue>
  </Photo>
);

/** 送った頼みごとが上に上がり、その下に、エージェントがしたことが並ぶ。 */
function Talk({ t }: { t: number }) {
  const { tutorial } = useTexts();
  const copy = useCopy();
  const send = go(t, 0, 0.6);
  const photo = between(HELD, GIVEN, send);
  const left = SHOT.x;
  return (
    <AgentWindow box={AGENT}>
      {/* 前の会話は、上へ流れて消える。 */}
      <g opacity={1 - send} transform={`translate(0 ${-60 * send})`}>
        <path className="line" d="M40 88h118M40 104h164M40 120h92" />
      </g>
      <rect
        {...between(OPEN, SHUT, send)}
        rx={mix(8, 7, send)}
        fill="var(--side)"
        stroke="var(--off)"
      />
      <rect {...between(OPEN, BUBBLE, send)} rx={8} fill="var(--side)" opacity={send} />
      {send === 1 && isBlinkOn(t) && (
        <rect x={46} y={220} width={1.5} height={12} fill="var(--ink)" />
      )}
      <Photo from={RANGE} to={photo} rx={4}>
        <Chart />
      </Photo>
      <PlayMark {...middle(photo)} r={mix(7, 6, send)} />
      <text x={mix(47, 93, send)} y={mix(226, 93, send)} fontSize={11}>
        {tutorial.message}
      </text>
      <Line x={left} y={123} opacity={seen(t, EDITS, Infinity)} isDone={t > TURNS + 0.7} isCode>
        Edit chart.css
      </Line>
      <Line x={left} y={140} opacity={seen(t, SHOOTS, Infinity)} isDone={t > FLIES + 0.8} isCode>
        take_screenshot
      </Line>
      {t >= FLIES + 0.8 && <Taken to={SHOT} />}
      <Line x={left} y={200} opacity={seen(t, ANSWERS, Infinity)} isDone>
        {copy.confirmed}
      </Line>
    </AgentWindow>
  );
}
