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
import { clock, type View } from "./parts";
import { Browser, handAt, RANGE, RUN, Trying } from "./Preview";
import { AT, HELD, SHOT, Taken, Talk } from "./Talk";

/** 停止を押す時刻、カニが出て渡し始める時刻、初めに戻り始める時刻、戻り終える時刻 */
const [PRESSED, GIVES, BACK, END] = [3.3, 3.5, 16.8, 17.6];
/** 渡し始めてから、動画をつかむまで */
const GRABS = 1.2;

/** 先頭の絵。録画している所から始まり、カニから渡し、エージェントが直し、録画して確かめる。 */
export const STORY: Film & { view: View } = {
  length: END,
  view: { width: 1122, height: 524, crop: 410 },
  cuts: [
    { at: 0, still: 2.3 },
    { at: GIVES, still: GIVES + AT.typed },
    { at: GIVES + AT.sends, still: GIVES + AT.answers + 1 },
  ],
};

/** 録画の初めから、通知を送り始めるまでと、停止を押しに行く時刻 */
const [WAITS, LEAVES] = [0.2, 2.5];

interface StoryProps {
  t: number;
  /** 文の幅を測れるか。書き出した HTML では測れないので、幅で形が決まる録画のボタンを出さない。 */
  canMeasure?: boolean;
}

export function Story({ t, canMeasure = true }: StoryProps) {
  const give = t - GIVES;
  const back = go(t, BACK, END);
  // 直すと、開発中のページが読み直され、エージェントが初めから試す。
  const isFixed = give >= AT.turns;
  const tried = isFixed ? give - AT.replays : t - WAITS;
  const fly = go(give, AT.flies, AT.lands);
  const pan: CSSProperties = { "--pan": `${panAt(t)}px` };
  return (
    <g className="pan" style={pan}>
      <Browser />
      <Trying s={Math.min(RUN, Math.max(0, tried))} isFixed={isFixed} />
      <Fade opacity={back}>
        <Trying s={0} isFixed={false} />
      </Fade>
      <Talk t={back < 0.5 ? give : 0} opacity={Math.abs(2 * back - 1)} />
      {canMeasure && (
        <Fade opacity={t < GIVES ? 1 : back}>
          <Stopping t={t < GIVES ? t : 0} />
        </Fade>
      )}
      {give >= 0 && give < AT.sends && <Hand t={give} />}
      <Fade opacity={seen(give, AT.shoots + 0.1, AT.flies + 0.1, 0.15)}>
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

/** 録画の枠と、通知を送ってから停止を押しに行くカーソル */
function Stopping({ t }: { t: number }) {
  const { screen } = useTexts();
  const stop = middle(stopBox(RANGE, screen.stop));
  const spot = handAt(Math.max(0, t - WAITS));
  const leave = go(t, LEAVES, PRESSED - 0.2);
  return (
    <>
      <Recording range={RANGE} time={clock(t + 2)} isDown={t > PRESSED} />
      <Pointer
        x={mix(spot.x, stop.x, leave)}
        y={mix(spot.y, stop.y + 1, leave)}
        isDown={t > PRESSED || spot.isDown}
      />
    </>
  );
}

/** 知らせの大きさと場所。カニが目に入るように、本物より広げる。 */
const SCALE = 1.5;
const PLACE = { x: 452, y: 330 };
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
      <Trying s={RUN} isFixed={false} />
    </Photo>
    <PlayMark {...middle(to)} r={14} />
  </>
);
