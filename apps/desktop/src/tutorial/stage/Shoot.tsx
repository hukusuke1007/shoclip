import { useTexts } from "../../texts";
import { type Film, go, mix, seen, snap, widthOf } from "./motion";
import {
  AppWindow,
  around,
  type Box,
  Fade,
  HEIGHT,
  KeyCaps,
  MenuBar,
  Notice,
  Photo,
  photoBox,
  PlayMark,
  Pointer,
  SETTINGS_WIDTH,
  SettingsWindow,
  WIDTH,
} from "./parts";

/** 動画の場面と、キーを変える場面が始まる時刻 */
const VIDEO = 4.8;
const CHANGE = 11.8;
/** 場面の中で、範囲を選び終える時刻 */
const CHOSEN = 2.35;
/** 録画の長さ */
const REEL = 2.5;

export const SHOOT: Film = {
  length: 16.6,
  cuts: [
    { at: 0, still: 3.6 },
    { at: VIDEO, still: VIDEO + CHOSEN + 1 },
    { at: CHANGE, still: CHANGE + 4 },
  ],
};

const WINDOW: Box = { x: 44, y: 42, width: 464, height: 250 };
export const CARD: Box = { x: 220, y: 78, width: 224, height: 120 };
const RANGE = around(CARD, 10);
const CENTER = { x: RANGE.x + RANGE.width / 2, y: RANGE.y + RANGE.height / 2 };

const BARS = [0.42, 0.66, 0.5, 0.82, 0.6, 0.94, 0.74];

/** 撮られるもの。録画している間（`t` が 0 から `REEL` まで）は、棒が動く。 */
export function Chart({ t = 0 }: { t?: number }) {
  const { x, y, width, height } = CARD;
  const step = (width - 24) / BARS.length;
  const sway = 0.26 * Math.sin(Math.PI * Math.min(1, Math.max(0, t / REEL)));
  return (
    <>
      <rect {...CARD} rx={7} fill="var(--side)" stroke="var(--line)" />
      <path className="line" d={`M${x + 14} ${y + 16}h76M${x + 14} ${y + 27}h45`} />
      {BARS.map((bar, index) => {
        const tall = (height - 46) * Math.min(1, bar + sway * Math.sin(t * 5 + index * 0.9));
        return (
          <rect
            key={bar}
            x={x + 12 + step * (index + 0.16)}
            y={y + height - 10 - tall}
            width={step * 0.68}
            height={tall}
            rx={2.5}
            fill="var(--off)"
          />
        );
      })}
    </>
  );
}

const clock = (t: number) => `0:0${Math.min(3, Math.floor(t * 1.4))}`;

/** ショートカットを押し、範囲を選んで、画像か動画を撮る。 */
export function Shoot({ t, image, video }: { t: number; image: string; video: string }) {
  const reel = t - VIDEO - CHOSEN;
  const isRecording = reel >= 0 && reel < REEL;
  return (
    <>
      <AppWindow {...WINDOW} hasSide />
      <Chart t={reel} />
      <Take t={t} shortcut={image} saved={CHOSEN} isVideo={false} />
      <Take t={t - VIDEO} shortcut={video} saved={CHOSEN + REEL} isVideo />
      {isRecording && <Recording t={reel} />}
      <ChangeKeys t={t - CHANGE} shortcut={image} />
      <MenuBar time={isRecording ? clock(reel) : undefined} turn={snap(t, 2.3, 3.1)} />
    </>
  );
}

interface TakeProps {
  t: number;
  shortcut: string;
  /** 知らせが出る時刻 */
  saved: number;
  isVideo: boolean;
}

function Take({ t, shortcut, saved, isVideo }: TakeProps) {
  const down = t < 1.25 ? Math.ceil((t - 0.7) / 0.12) : 0;
  const photo = photoBox(CENTER.x, CENTER.y - 4, RANGE);
  return (
    <>
      <Fade opacity={seen(t, 0.2, 1.35)}>
        <KeyCaps shortcut={shortcut} down={down} />
      </Fade>
      <Fade opacity={seen(t, 1.2, CHOSEN + 0.05, 0.12)}>
        <Selection at={go(t, 1.5, 2.15)} />
      </Fade>
      <Fade opacity={seen(t, saved, saved + 2.2)}>
        {/* 後ろの画面と、撮ったものを見分けられるようにする。 */}
        <rect {...WINDOW} rx={9} fill="var(--panel)" fillOpacity={0.78} />
        <g transform={`translate(0 ${mix(6, 0, go(t, saved - 0.2, saved + 0.35))})`}>
          <Notice photo={photo} turn={snap(t, saved + 0.35, saved + 1.1)}>
            <Photo from={RANGE} to={photo} rx={9}>
              <Chart />
            </Photo>
            {isVideo && <PlayMark {...CENTER} y={CENTER.y - 4} r={14} />}
          </Notice>
        </g>
      </Fade>
    </>
  );
}

/** 範囲をドラッグして選ぶ。 */
function Selection({ at }: { at: number }) {
  const { x, y } = RANGE;
  const [width, height] = [RANGE.width * at, RANGE.height * at];
  const cross = `M${x + width - 10} ${y + height}h20m-10-10v20`;
  return (
    <>
      <path
        d={`M0 0h${WIDTH}v${HEIGHT}H0zM${x} ${y}h${width}v${height}h${-width}z`}
        fill="#0a0e12"
        fillOpacity={0.42}
        fillRule="evenodd"
      />
      <rect x={x} y={y} width={width} height={height} fill="none" stroke="#fff" />
      <path d={cross} stroke="#000" strokeWidth={3} />
      <path d={cross} stroke="#fff" />
    </>
  );
}

const CARRY = "M8 1v14M1 8h14M6 3l2-2 2 2M6 13l2 2 2-2M3 6 1 8l2 2M13 6l2 2-2 2";

/** 赤い枠と停止ボタン。最後に停止を押す。 */
function Recording({ t }: { t: number }) {
  const { screen } = useTexts();
  const face = widthOf(screen.stop, 12, 500) + 31;
  const right = RANGE.x + RANGE.width + 2;
  const stop = { x: right - face - 3, y: RANGE.y + RANGE.height + 10 };
  const bar = { x: stop.x - 62, y: stop.y - 3, width: face + 65, height: 28 };
  const at = go(t, 1.1, 2);
  const isDown = t > REEL - 0.3;
  return (
    <>
      <rect {...around(RANGE, 1.5)} rx={2} fill="none" stroke="var(--record)" strokeWidth={2} />
      <g color="#f6f6f7">
        <rect {...bar} rx={9} fill="#1c1c1e" stroke="#6a6a70" />
        <path
          d={CARRY}
          transform={`translate(${bar.x + 8} ${bar.y + 8}) scale(.75)`}
          fill="none"
          stroke="#bcbcc3"
          strokeWidth={1.5}
        />
        <text x={bar.x + 28} y={bar.y + 18.5} fontWeight={600}>
          {clock(t)}
        </text>
        <rect {...stop} width={face} height={22} rx={6} fill={isDown ? "#b92015" : "#d42a1e"} />
        <rect x={stop.x + 8} y={stop.y + 7} width={8} height={8} rx={1.5} fill="#fff" />
        <text x={stop.x + 22} y={stop.y + 15.2} fontWeight={500}>
          {screen.stop}
        </text>
      </g>
      <Pointer
        x={mix(CENTER.x + 20, stop.x + face / 2, at)}
        y={mix(CENTER.y + 10, stop.y + 12, at)}
        isDown={isDown}
      />
    </>
  );
}

const PLACE = { x: 131, y: 74 };

/** 設定で、ショートカットを変える。 */
function ChangeKeys({ t, shortcut }: { t: number; shortcut: string }) {
  const { settings } = useTexts();
  const [clicked, done] = [1.5, 3];
  const waits = t > clicked && t < done;
  const label = waits ? settings.pressKeys : t < clicked ? shortcut : "⌥⌘6";
  const width = widthOf(label, 12, 500) + 24;
  const come = go(t, 0.5, 1.35);
  const leave = go(t, done, done + 0.5);
  const button = PLACE.x + SETTINGS_WIDTH - 46;
  return (
    <Fade opacity={seen(t, 0, SHOOT.length - CHANGE)}>
      <rect width={WIDTH} height={HEIGHT} fill="var(--back)" fillOpacity={0.72} />
      <SettingsWindow {...PLACE} name={settings.shortcut}>
        {(end) => (
          <>
            <rect
              x={end - width}
              y={PLACE.y + 70}
              width={width}
              height={24}
              rx={6}
              fill="var(--inner)"
              stroke={waits ? "var(--wait)" : "none"}
              strokeWidth={2.5}
            />
            <text x={end - width / 2} y={PLACE.y + 86.5} fontWeight={500} textAnchor="middle">
              {label}
            </text>
          </>
        )}
      </SettingsWindow>
      {!waits && (
        <Pointer
          x={mix(mix(PLACE.x + 130, button, come), button - 24, leave)}
          y={mix(mix(PLACE.y + 150, PLACE.y + 84, come), PLACE.y + 128, leave)}
          isDown={t > clicked - 0.12 && t < done}
        />
      )}
    </Fade>
  );
}
