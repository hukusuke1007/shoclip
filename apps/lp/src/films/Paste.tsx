import { AgentWindow, Typed } from "@app/tutorial/stage/agent";
import { Selection } from "@app/tutorial/stage/capture";
import { Chart, RANGE, Veil } from "@app/tutorial/stage/Chart";
import { go, isBlinkOn, mix, seen, snap } from "@app/tutorial/stage/motion";
import {
  AppWindow,
  between,
  type Box,
  Fade,
  KeyCaps,
  MenuBar,
  Notice,
  Photo,
  photoBox,
} from "@app/tutorial/stage/parts";
import { useCopy } from "../copy";
import { useOs } from "../os";
import { LEFT, PlacedChart, rangeAt, RATIO, RIGHT, type Short } from "./parts";

export const PASTE: Short = { length: 10, still: 7.6 };
/** 撮った時刻と、貼った時刻 */
const [TOOK, PASTED] = [2.3, 4.7];
/** 初めに戻る前に、撮ったものが消える時刻 */
const END = PASTE.length - 0.3;

const TARGET = rangeAt(147, 150, 0.9);
const HELD = photoBox(147, 144, RANGE);
/** エージェントの入力欄と、そこに入った写真 */
const FIELD: Box = { x: 306, y: 162, width: 210, height: 74 };
const SMALL: Box = { x: 316, y: 171, width: 62, height: 62 * RATIO };

/** 画像を撮り、入力欄に貼って、頼みごとを書く。 */
export function Paste({ t }: { t: number }) {
  const copy = useCopy();
  const keys = useOs();
  const fly = go(t, PASTED, PASTED + 0.7);
  const isIn = fly === 1;
  const down = (from: number) => (t < from + 0.7 ? Math.ceil((t - from) / 0.12) : 0);
  return (
    <>
      <AppWindow {...LEFT} />
      <PlacedChart range={TARGET} />
      <AgentWindow box={RIGHT}>
        <path className="line" d="M310 88h118M310 104h164M310 120h92" />
        <rect {...FIELD} rx={8} fill="var(--side)" stroke="var(--off)" />
        {/* 貼るまでは欄の先頭で、貼った後は写真の下で、カーソルが点滅する。 */}
        <Typed
          x={SMALL.x + 1}
          y={isIn && t < END ? 226 : 184}
          text={isIn && t < END ? copy.bigger : ""}
          at={go(t, PASTED + 1, PASTED + 2.4)}
          hasCaret={isBlinkOn(t)}
        />
      </AgentWindow>
      <Fade opacity={seen(t, 1.2, TOOK + 0.05, 0.12)}>
        <Selection range={TARGET} at={go(t, 1.5, 2.15)} />
      </Fade>
      <Fade opacity={seen(t, TOOK, END)}>
        <Veil box={LEFT} />
        <g transform={`translate(0 ${mix(6, 0, go(t, TOOK - 0.2, TOOK + 0.35))})`}>
          <Notice photo={HELD} turn={snap(t, TOOK + 0.35, TOOK + 1.1)}>
            <Photo from={RANGE} to={HELD} rx={9}>
              <Chart />
            </Photo>
          </Notice>
        </g>
      </Fade>
      {/* 貼っても、カニの写真は残る。写しを飛ばす。 */}
      <Fade opacity={seen(t, PASTED, END, 0.1)}>
        <Photo from={RANGE} to={between(HELD, SMALL, fly)} rx={mix(9, 4, fly)}>
          <Chart />
        </Photo>
      </Fade>
      <Fade opacity={seen(t, 0.2, 1.35)}>
        <KeyCaps shortcut={keys.image} down={down(0.7)} />
      </Fade>
      <Fade opacity={seen(t, 3.7, PASTED + 0.15)}>
        <KeyCaps shortcut={keys.paste} down={down(4.2)} />
      </Fade>
      <MenuBar turn={snap(t, TOOK, TOOK + 0.8)} />
    </>
  );
}
