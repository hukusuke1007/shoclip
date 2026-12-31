import { useTexts } from "@app/texts";
import { Corners, Recording, stopBox } from "@app/tutorial/stage/capture";
import { type Film, go, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  between,
  type Box,
  Fade,
  middle,
  Notice,
  Photo,
  photoBox,
  PlayMark,
  Pointer,
} from "@app/tutorial/stage/parts";
import type { CSSProperties } from "react";
import { clock } from "./parts";
import { Browser, LAST, RANGE, RunChart, spotOf } from "./RunLog";
import { AT, HELD, SHOT, Taken, Talk } from "./Talk";

declare module "react" {
  interface CSSProperties {
    /** 狭い画面で、絵を横にずらす長さ */
    "--pan"?: string;
  }
}

/** 停止を押す時刻、カニが出て渡し始める時刻、初めに戻り始める時刻、戻り終える時刻 */
const [PRESSED, GIVES, BACK, END] = [3.3, 3.5, 17, 17.8];
/** 渡し始めてから、動画をつかむまで */
const GRABS = 1.2;

/** 先頭の絵。録画している所から始まり、カニから渡し、エージェントが直して撮って確かめる。 */
export const STORY: Film = {
  length: END,
  cuts: [
    { at: 0, still: 1.9 },
    { at: GIVES, still: GIVES + AT.typed },
    { at: GIVES + AT.sends, still: GIVES + AT.answers + 1 },
  ],
};

/** 録画の間に指す日。吹き出しが切れる、右の端まで動かす。1つを見せる秒数と、指し終える時刻 */
const PATH = [19, 25, 26, 29, LAST];
const [EACH, LEAVES] = [0.32, 2.55];
const dayAt = (t: number) => PATH[Math.min(PATH.length - 1, Math.floor(t / EACH))];

interface StoryProps {
  t: number;
  /** 文の幅を測れるか。書き出した HTML では測れないので、幅で形が決まる録画のボタンを出さない。 */
  canMeasure?: boolean;
}

export function Story({ t, canMeasure = true }: StoryProps) {
  const give = t - GIVES;
  const back = go(t, BACK, END);
  const isChecked = give > AT.turns - 0.3 && back < 0.5;
  const fly = go(give, AT.flies, AT.lands);
  const pan: CSSProperties = { "--pan": `${panAt(t)}px` };
  return (
    <g className="pan" style={pan}>
      <Browser />
      <RunChart
        day={isChecked ? LAST : t < LEAVES ? dayAt(t) : undefined}
        fixed={go(give, AT.turns, AT.turns + 0.35)}
      />
      <Talk t={back < 0.5 ? give : 0} opacity={Math.abs(2 * back - 1)} />
      <Fade opacity={seen(give, AT.turns - 0.3, BACK - GIVES + 0.4)}>
        <Pointer {...spotOf(LAST)} isDown={false} />
      </Fade>
      {canMeasure && (
        <Fade opacity={t < GIVES ? 1 : back}>
          <Stopping t={t < GIVES ? t : 0} />
        </Fade>
      )}
      {give >= 0 && give < AT.sends && <Hand t={give} />}
      <Fade opacity={seen(give, AT.shoots + 0.2, AT.flies + 0.1, 0.15)}>
        <Corners {...RANGE} />
      </Fade>
      {fly > 0 && fly < 1 && <Taken to={between(RANGE, SHOT, fly)} />}
    </g>
  );
}

/** 狭い画面では、していることのある窓だけを映す。広い画面では使わない。 */
function panAt(t: number) {
  const give = t - GIVES;
  const isAtAgent =
    go(give, 1.3, 2.2) -
    go(give, AT.turns - 0.6, AT.turns) +
    go(give, AT.flies, AT.lands) -
    go(t, BACK, END);
  return mix(55, -357, isAtAgent);
}

/** 録画の枠と、棒をなぞってから停止を押しに行くカーソル */
function Stopping({ t }: { t: number }) {
  const { screen } = useTexts();
  const stop = middle(stopBox(RANGE, screen.stop));
  const spot = spotOf(dayAt(t));
  const leave = go(t, LEAVES, PRESSED - 0.2);
  return (
    <>
      <Recording range={RANGE} time={clock(t + 2)} isDown={t > PRESSED} />
      <Pointer
        x={mix(spot.x, stop.x, leave)}
        y={mix(spot.y, stop.y + 1, leave)}
        isDown={t > PRESSED}
      />
    </>
  );
}

/** 知らせの大きさと場所。カニが目に入るように、本物より広げる。 */
const SCALE = 1.5;
const PLACE = { x: 470, y: 344 };
const INSIDE = photoBox(0, 0, RANGE);
const SHOWN: Box = {
  x: PLACE.x + INSIDE.x * SCALE,
  y: PLACE.y + INSIDE.y * SCALE,
  width: INSIDE.width * SCALE,
  height: INSIDE.height * SCALE,
};
/** 入力欄の上まで運んだ動画 */
const MOVED: Box = {
  x: HELD.x + 40,
  y: HELD.y - 6,
  width: 190,
  height: (190 * RANGE.height) / RANGE.width,
};

/** カニが差し出す動画を、エージェントの入力欄へドラッグする。 */
function Hand({ t }: { t: number }) {
  const isHeld = t >= GRABS;
  const carried = between(SHOWN, MOVED, go(t, GRABS + 0.1, 2.2));
  const reel = between(carried, HELD, go(t, AT.drops - 0.25, AT.drops));
  const hand = middle(reel);
  const come = go(t, 0.4, 1.1);
  return (
    <>
      {/* 本物と同じように、つかんだ動画は、カニの後ろを通る。 */}
      {isHeld && t < AT.drops && <Reel to={reel} />}
      <Fade opacity={seen(t, 0, AT.drops + 0.5)}>
        <g
          transform={`translate(${PLACE.x} ${PLACE.y + mix(10, 0, go(t, 0, 0.45))}) scale(${SCALE})`}
        >
          <Notice photo={INSIDE} turn={isHeld ? [10, 10] : snap(t, 0.2, 1)}>
            {!isHeld && <Reel to={INSIDE} />}
          </Notice>
        </g>
      </Fade>
      <Fade opacity={seen(t, 0.3, AT.drops + 0.6)}>
        <Pointer
          x={mix(PLACE.x + 170, hand.x, come)}
          y={mix(PLACE.y + 150, hand.y + 14, come)}
          isDown={isHeld && t < AT.drops}
        />
      </Fade>
    </>
  );
}

/** 撮った動画 */
const Reel = ({ to }: { to: Box }) => (
  <>
    <Photo from={RANGE} to={to} rx={8}>
      <RunChart day={LAST} />
    </Photo>
    <PlayMark {...middle(to)} r={14} />
  </>
);
