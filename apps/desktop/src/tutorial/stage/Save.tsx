import { useTexts } from "../../texts";
import { Chart, RANGE } from "./Chart";
import { type Film, go, mix, seen } from "./motion";
import {
  between,
  type Box,
  Fade,
  MENU_ROW,
  MenuBar,
  Notice,
  Photo,
  photoBox,
  PlayMark,
  Pointer,
  PopupMenu,
  SETTINGS_WIDTH,
  SettingsWindow,
} from "./parts";

/** 動画の場面、保存先を変える場面、変えた後にもう一度撮る場面が始まる時刻 */
const VIDEO = 2.7;
const CHANGE = 5.6;
const AGAIN = 9.5;

export const SAVE: Film = {
  length: 13.2,
  cuts: [
    { at: 0, still: 2.4 },
    { at: VIDEO, still: VIDEO + 0.8 },
    { at: CHANGE, still: CHANGE + 2.8 },
  ],
};

const CENTER = { x: 196, y: 148 };

/** 撮ったものがデスクトップに入り、設定で保存先を変える。 */
export function Save({ t }: { t: number }) {
  return (
    <>
      <Drop t={t} y={60} name="10.32.05.png" isVideo={false} />
      <Drop t={t - VIDEO} y={160} name="10.32.48.mp4" isVideo />
      <ChangeFolder t={t - CHANGE} />
      <Refile t={t - AGAIN} />
      <MenuBar />
    </>
  );
}

/** `width` の幅で置いた写真 */
const small = (x: number, y: number, width: number): Box => ({
  x: x - width / 2,
  y,
  width,
  height: (width * RANGE.height) / RANGE.width,
});

interface HandProps {
  t: number;
  /** 写真が入る場所 */
  to: Box;
  /** 入った写真が消える時刻 */
  end: number;
  isVideo?: boolean;
  /** 途中で持ち上げる高さ */
  lift?: number;
}

/** カニが持っている写真が、`to` に入る。 */
function Hand({ t, to, end, isVideo = false, lift = 0 }: HandProps) {
  const held = photoBox(CENTER.x, CENTER.y, RANGE);
  const fly = go(t, 1.1, 1.85);
  const way = between(held, to, fly);
  const now = { ...way, y: way.y - lift * Math.sin(Math.PI * fly) };
  const open = fly > 0 ? mix(10, 0, go(t, 1.5, 2)) : 0;
  const photo = (
    <>
      <Photo from={RANGE} to={now} rx={mix(9, 2.5, fly)}>
        <Chart />
      </Photo>
      {isVideo && (
        <PlayMark x={now.x + now.width / 2} y={now.y + now.height / 2} r={mix(14, 8, fly)} />
      )}
    </>
  );
  return (
    <>
      <Fade opacity={seen(t, 0.05, 2.5)}>
        <Notice photo={held} turn={[open, open]}>
          {fly === 0 && photo}
        </Notice>
      </Fade>
      {fly > 0 && <Fade opacity={seen(t, 1, end)}>{photo}</Fade>}
    </>
  );
}

interface DropProps {
  t: number;
  /** デスクトップでの場所 */
  y: number;
  name: string;
  isVideo: boolean;
}

/** 撮ったものが、デスクトップのファイルになる。 */
function Drop({ t, y, name, isVideo }: DropProps) {
  const end = SAVE.length - (isVideo ? VIDEO : 0);
  return (
    <>
      <Hand t={t} to={small(494, y, 62)} end={end} isVideo={isVideo} />
      <Fade opacity={seen(t, 1.75, end)}>
        {["ShoClip 2026-12-31", name].map((line, row) => (
          <text key={line} x={494} y={y + 52 + row * 11} className="file">
            {line}
          </text>
        ))}
      </Fade>
    </>
  );
}

/** 保存先を変えた後に撮ったものは、そのフォルダに入る。 */
function Refile({ t }: { t: number }) {
  const { folders } = useTexts();
  const end = SAVE.length - AGAIN;
  const [x, y] = [396, 118];
  const opacity = seen(t, 0, end);
  return (
    <>
      <Fade opacity={opacity}>
        <path
          className="folder"
          d={`M${x - 36} ${y + 6}a6 6 0 0 1 6-6h17l7 7h36a6 6 0 0 1 6 6v36h-72z`}
        />
      </Fade>
      {/* 横からではなく、フォルダの口から入れる。 */}
      <Hand t={t} to={small(x, y + 11, 56)} end={end} lift={52} />
      <Fade opacity={opacity}>
        <rect className="folder front" x={x - 36} y={y + 22} width={72} height={34} rx={6} />
        <text x={x} y={y + 71} className="file">
          {folders.downloads}
        </text>
      </Fade>
    </>
  );
}

const PLACE = { x: 60, y: 74 };
/** メニューの「ダウンロード」の順番 */
const DOWNLOADS = 2;

/** 設定で、保存先を変える。 */
function ChangeFolder({ t }: { t: number }) {
  const { folders, settings } = useTexts();
  const [clicked, chosen] = [1.5, 3];
  const end = PLACE.x + SETTINGS_WIDTH - 24;
  const menu = { right: end + 6, y: PLACE.y + 66 };
  const come = go(t, 0.5, 1.35);
  const pick = go(t, 1.9, 2.6);
  const isDown = [clicked, chosen].some((at) => t > at - 0.12 && t < at);
  const y = mix(
    mix(PLACE.y + 156, PLACE.y + 82, come),
    menu.y + 4 + MENU_ROW * (DOWNLOADS + 0.5),
    pick,
  );
  return (
    <Fade opacity={seen(t, 0, AGAIN - CHANGE + 0.1)}>
      <SettingsWindow {...PLACE} name={settings.folder}>
        {(right) => (
          <>
            <text x={right - 14} y={PLACE.y + 86.5} textAnchor="end">
              {t < chosen ? folders.desktop : folders.downloads}
            </text>
            <path className="prompt" d={`m${right - 7} ${PLACE.y + 80} 3-3 3 3m-6 5 3 3 3-3`} />
          </>
        )}
      </SettingsWindow>
      {t > clicked && t < chosen && (
        <PopupMenu
          {...menu}
          items={[folders.desktop, folders.movies, folders.downloads, settings.other]}
          pointed={Math.max(0, Math.floor((y - menu.y - 4) / MENU_ROW))}
        />
      )}
      <Pointer x={mix(mix(PLACE.x + 116, end - 22, come), end - 13, pick)} y={y} isDown={isDown} />
    </Fade>
  );
}
