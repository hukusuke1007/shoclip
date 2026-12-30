import { useTexts } from "../../texts";
import { type Film, go, mix, seen, snap, widthOf } from "./motion";
import { AppWindow, around, type Box, Fade, MenuBar, Photo } from "./parts";

export const ASK: Film = { length: 10.5, cuts: [{ at: 0, still: 9 }] };

const TERMINAL: Box = { x: 22, y: 44, width: 252, height: 206 };
const WINDOW: Box = { x: 296, y: 44, width: 234, height: 206 };
const FORM: Box = { x: 325, y: 84, width: 176, height: 126 };
const RANGE = around(FORM, 10);

/** 端末の文の大きさ、左端、1行目 */
const SIZE = 11;
const LEFT = TERMINAL.x + 32;
const TOP = TERMINAL.y + 44;
/** 端末に出る写真 */
const SMALL: Box = {
  x: LEFT,
  y: TOP + 43,
  width: RANGE.width * 0.42,
  height: RANGE.height * 0.42,
};

/** 頼まれたエージェントが、画面を撮って確かめ、ボタンのずれを直す。 */
export function Ask({ t }: { t: number }) {
  const { tutorial } = useTexts();
  const typed = tutorial.ask.slice(0, Math.round(tutorial.ask.length * go(t, 0.4, 1.8)));
  const fly = go(t, 3.5, 4.3);
  const photo: Box = {
    x: mix(RANGE.x, SMALL.x, fly),
    y: mix(RANGE.y, SMALL.y, fly),
    width: mix(RANGE.width, SMALL.width, fly),
    height: mix(RANGE.height, SMALL.height, fly),
  };
  return (
    <>
      <AppWindow {...TERMINAL} />
      <AppWindow {...WINDOW} />
      <Form off={mix(16, 0, go(t, 6.6, 7.2))} />
      <path className="prompt" d={`M${LEFT - 17} ${TOP - 7.5}l4 4-4 4`} />
      <text x={LEFT} y={TOP} fontSize={SIZE}>
        {typed}
      </text>
      {t < 2.1 && Math.floor(t * 2.5) % 2 === 0 && (
        <rect
          x={LEFT + widthOf(typed, SIZE) + 1.5}
          y={TOP - 10}
          width={1.5}
          height={13}
          fill="var(--ink)"
        />
      )}
      <Fade opacity={seen(t, 2.7, 3.6, 0.15)}>
        <Corners />
      </Fade>
      <Line at={TOP + 26} opacity={seen(t, 2.1, ASK.length)} isDone={t > 4.3} isCode>
        take_screenshot
      </Line>
      {t > 3.4 && (
        <Fade opacity={seen(t, 3.4, ASK.length, 0.1)}>
          <Photo from={RANGE} to={photo}>
            <Form off={16} />
          </Photo>
        </Fade>
      )}
      <Line at={SMALL.y + SMALL.height + 21} opacity={seen(t, 5.4, ASK.length)} isDone>
        {tutorial.fixed}
      </Line>
      {/* 撮っている間は、本物と同じように、メニューバーのカニだけが動く。 */}
      <MenuBar turn={snap(t, 2.7, 4.3)} />
    </>
  );
}

interface LineProps {
  at: number;
  opacity: number;
  isDone: boolean;
  isCode?: boolean;
  children: string;
}

/** エージェントの答えの1行 */
function Line({ at, opacity, isDone, isCode, children }: LineProps) {
  return (
    <Fade opacity={opacity}>
      <circle cx={LEFT - 14} cy={at - 4} r={3} fill={isDone ? "var(--ink)" : "var(--off)"} />
      <text x={LEFT} y={at} fontSize={SIZE} className={isCode ? "code" : undefined}>
        {children}
      </text>
    </Fade>
  );
}

/** 撮っている範囲のかど */
function Corners() {
  const { x, y, width, height } = RANGE;
  const [right, bottom] = [x + width, y + height];
  return (
    <path
      className="corners"
      d={`M${x} ${y + 12}v-12h12M${right - 12} ${y}h12v12M${right} ${bottom - 12}v12h-12M${x + 12} ${bottom}h-12v-12`}
    />
  );
}

/** 入力欄が2つとボタン。ボタンは、右へ `off` だけずれている。 */
function Form({ off }: { off: number }) {
  const { x, y, width } = FORM;
  const field = { x: x + 12, width: width - 24, height: 26, rx: 4 };
  const button = { ...field, x: field.x + off, y: y + 82 + off * 0.3 };
  return (
    <>
      <rect {...FORM} rx={7} fill="var(--side)" stroke="var(--line)" />
      <rect {...field} y={y + 12} fill="var(--panel)" stroke="var(--off)" />
      <rect {...field} y={y + 46} fill="var(--panel)" stroke="var(--off)" />
      <path className="line" d={`M${x + 21} ${y + 25}h60M${x + 21} ${y + 59}h39`} />
      <rect {...button} fill="var(--sub)" />
      <path className="line" d={`M${button.x + field.width / 2 - 14} ${button.y + 13}h28`} />
    </>
  );
}
