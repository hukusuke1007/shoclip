import { type ReactNode, useId } from "react";
import { CHECK, FOLDER, TRASH } from "../../marks";
import { useTexts } from "../../texts";
import { keysOf, mix, widthOf } from "./motion";

/** 絵の大きさ。1 が 1 ポイント。 */
export const WIDTH = 552;
export const HEIGHT = 272;

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** 真ん中 */
export const middle = (box: Box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

/** 四方を `by` だけ広げる。 */
export const around = ({ x, y, width, height }: Box, by: number): Box => ({
  x: x - by,
  y: y - by,
  width: width + by * 2,
  height: height + by * 2,
});

/** `from` から `to` へ、形と場所を変える途中。 */
export const between = (from: Box, to: Box, at: number): Box => ({
  x: mix(from.x, to.x, at),
  y: mix(from.y, to.y, at),
  width: mix(from.width, to.width, at),
  height: mix(from.height, to.height, at),
});

export function Fade({ opacity, children }: { opacity: number; children: ReactNode }) {
  return opacity > 0 ? <g opacity={opacity}>{children}</g> : null;
}

/** 重なるものの、浮いた面。影は、ぼかすと描き直しが重いので、ずらした面で付ける。 */
function Plate({ rx, opacity = 1, ...box }: Box & { rx: number; opacity?: number }) {
  return (
    <>
      <rect {...around(box, 1.5)} y={box.y + 1} rx={rx + 1.5} fill="var(--shade)" />
      <rect {...box} rx={rx} fill="var(--panel)" fillOpacity={opacity} stroke="var(--edge)" />
    </>
  );
}

/** 打った文と、エージェントの答えの大きさ */
export const LETTER = 11;

interface TypedProps {
  x: number;
  y: number;
  text: string;
  /** 打ち終えた割合。0 から 1 */
  at: number;
  /** カーソルを出すか */
  hasCaret: boolean;
}

/** 打っている途中の文 */
export function Typed({ x, y, text, at, hasCaret }: TypedProps) {
  const typed = text.slice(0, Math.round(text.length * at));
  return (
    <>
      <text x={x} y={y} fontSize={LETTER}>
        {typed}
      </text>
      {hasCaret && (
        <rect
          x={x + widthOf(typed, LETTER) + 1.5}
          y={y - 10}
          width={1.5}
          height={13}
          fill="var(--ink)"
        />
      )}
    </>
  );
}

function Mark({ path, x, y, size }: { path: string; x: number; y: number; size: number }) {
  return (
    <path
      d={path}
      transform={`translate(${x} ${y}) scale(${size / 16})`}
      fill="none"
      stroke="currentColor"
      strokeWidth={1.5}
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  );
}

const TIP = "M4.86 7.39 7.41 4.46A3.5 3.5 0 1 1 4.78 3.51Z";
const ARM = "M5.6 14.5C4.9 13.2 4.7 12 4.9 10";
const SHELL =
  "M2.6 20.6C2.6 15 6.4 11.6 12 11.6S21.4 15 21.4 20.6C21.4 21.3 20.9 21.7 20.3 21.7H3.7C3.1 21.7 2.6 21.3 2.6 20.6Z";

const CLOSED: [number, number] = [0, 0];

interface CrabProps {
  x: number;
  y: number;
  size: number;
  fill: string;
  face: string;
  /** まわりの線の色 */
  edge?: string;
  /** 左右のハサミを、外へ開く角度 */
  turn?: [number, number];
}

/** 形は `app-icon.svg` と同じ。 */
function Crab({ x, y, size, fill, face, edge, turn = CLOSED }: CrabProps) {
  const claws = (color: string, tip: number, arm: number) => (
    <g fill={color} stroke={color}>
      {["", "matrix(-1 0 0 1 24 0) "].map((flip, side) => (
        <g key={flip} transform={`${flip}rotate(${-turn[side]} 5.6 14.5)`}>
          <path d={TIP} strokeWidth={tip} />
          <path d={ARM} strokeWidth={arm} fill="none" />
        </g>
      ))}
    </g>
  );
  return (
    <g
      transform={`translate(${x} ${y}) scale(${size / 24})`}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {edge && claws(edge, 1.7, 3.2)}
      {edge && <path d={SHELL} fill={edge} stroke={edge} strokeWidth={0.8} />}
      {claws(fill, 0.9, 2.4)}
      <path d={SHELL} fill={fill} />
      <circle cx={8.5} cy={16.2} r={1.35} fill={face} />
      <circle cx={15.5} cy={16.2} r={1.35} fill={face} />
      <path d="M10.5 17.7C11.1 18.7 12.9 18.7 13.5 17.7" fill="none" stroke={face} />
    </g>
  );
}

/** 絵の中のメニューバー。録画中は `time` を渡すと、カニが赤くなる。 */
export function MenuBar({ time, turn }: { time?: string; turn?: [number, number] }) {
  const x = WIDTH - 92;
  return (
    <>
      <rect width={WIDTH} height={24} fill="var(--bar)" />
      <Crab
        x={x}
        y={2}
        size={20}
        fill={time ? "var(--record)" : "var(--ink)"}
        face="var(--panel)"
        turn={turn}
      />
      {time && (
        <text x={x - 6} y={16} fontSize={11} textAnchor="end">
          {time}
        </text>
      )}
      <path d={`M${WIDTH - 58} 12h12M${WIDTH - 34} 12h18`} className="line" />
    </>
  );
}

/** ほかのアプリの窓。製品より目立たないように、線だけで描く。 */
export function AppWindow({ hasSide = false, ...box }: Box & { hasSide?: boolean }) {
  const { x, y, width, height } = box;
  const side = width * 0.24;
  return (
    <>
      <Plate {...box} rx={9} />
      {hasSide && (
        <path
          d={`M${x + 9} ${y}h${side - 9}v${height}h${-side}v${9 - height}a9 9 0 0 1 9-9z`}
          fill="var(--side)"
        />
      )}
      <Dots x={x + 14} y={y + 14} />
      {hasSide && (
        <path
          className="line"
          d={[0.6, 0.42, 0.52, 0.36, 0.48]
            .map((length, row) => `M${x + 14} ${y + 40 + row * 16}h${length * side}`)
            .join("")}
        />
      )}
    </>
  );
}

/** 窓の左上のボタン */
function Dots({ x, y }: { x: number; y: number }) {
  return <path className="line dots" d={`M${x} ${y}h.01m11 0h.01m11 0h.01`} />;
}

interface PhotoProps {
  /** 写す範囲 */
  from: Box;
  to: Box;
  rx?: number;
  /** 範囲の中の絵 */
  children: ReactNode;
}

/** 撮ったもの。 */
export function Photo({ from, to, rx = 5, children }: PhotoProps) {
  const id = useId();
  return (
    <>
      <clipPath id={id}>
        <rect {...to} rx={rx} />
      </clipPath>
      <g clipPath={`url(#${id})`}>
        <rect {...to} fill="var(--panel)" />
        <g
          transform={`translate(${to.x} ${to.y}) scale(${to.width / from.width}) translate(${-from.x} ${-from.y})`}
        >
          {children}
        </g>
      </g>
      <rect {...to} rx={rx} fill="none" stroke="var(--edge)" />
    </>
  );
}

/** 動画の印 */
export function PlayMark({ x, y, r }: { x: number; y: number; r: number }) {
  return (
    <>
      <circle cx={x} cy={y} r={r} className="play" />
      <path
        d={`M${x - r * 0.3} ${y - r * 0.44}v${r * 0.88}l${r * 0.76} ${-r * 0.44}z`}
        fill="#fff"
      />
    </>
  );
}

/** 撮った後の知らせの大きさ。本物（`card.rs`）の寸法に掛ける。 */
const SCALE = 0.86;

/** 知らせの写真の場所。`range` の形のまま、`x`、`y` を真ん中にする。 */
export function photoBox(x: number, y: number, range: Box): Box {
  const width = 216 * SCALE;
  const height = (width * range.height) / range.width;
  return { x: x - width / 2, y: y - height / 2, width, height };
}

interface NoticeProps {
  photo: Box;
  turn?: [number, number];
  /** 写真。渡した後はない */
  children?: ReactNode;
}

/** 撮った後に、カニが写真を差し出す知らせ。 */
export function Notice({ photo, turn, children }: NoticeProps) {
  const rim = around(photo, 6 * SCALE);
  const [left, right, bottom] = [rim.x, rim.x + rim.width, rim.y + rim.height];
  const buttons = [
    { path: CHECK, x: right - 14 * SCALE, y: rim.y - 18 * SCALE, r: 14 * SCALE },
    { path: FOLDER, x: left + 17 * SCALE, y: bottom + 28 * SCALE, r: 17 * SCALE },
    { path: TRASH, x: right - 17 * SCALE, y: bottom + 28 * SCALE, r: 17 * SCALE },
  ];
  return (
    <>
      {children && <Plate {...rim} rx={17 * SCALE} opacity={0.85} />}
      {children}
      {buttons.map(({ path, x, y, r }) => (
        <g key={path}>
          <circle cx={x} cy={y} r={r} fill="var(--panel)" stroke="var(--edge)" />
          <Mark path={path} x={x - r * 0.52} y={y - r * 0.52} size={r * 1.04} />
        </g>
      ))}
      <Crab
        x={photo.x + photo.width / 2 - 46 * SCALE}
        y={bottom - 40 * SCALE}
        size={92 * SCALE}
        fill="#fff"
        face="#1c1c1e"
        edge="#1c1c1e"
        turn={turn}
      />
    </>
  );
}

const CAP = 38;

/** 押すキー。左から `down` 個が押されている。 */
export function KeyCaps({ shortcut, down }: { shortcut: string; down: number }) {
  const keys = keysOf(shortcut).map((key) => ({
    key,
    width: Math.max(CAP, widthOf(key, 18, 500) + 16),
  }));
  const gap = 8;
  const whole = keys.reduce((sum, { width }) => sum + width + gap, -gap);
  const y = HEIGHT - 54;
  let next = (WIDTH - whole) / 2;
  return keys.map(({ key, width }, index) => {
    const x = next;
    next += width + gap;
    const isDown = index < down;
    return (
      <g key={key}>
        <rect x={x} y={y + 3} width={width} height={CAP} rx={8} fill="var(--off)" />
        <g transform={`translate(0 ${isDown ? 2.5 : 0})`}>
          <rect
            x={x}
            y={y}
            width={width}
            height={CAP}
            rx={8}
            fill={isDown ? "var(--control-hover)" : "var(--panel)"}
            stroke="var(--off)"
          />
          <text x={x + width / 2} y={y + 25.5} fontSize={18} fontWeight={500} textAnchor="middle">
            {key}
          </text>
        </g>
      </g>
    );
  });
}

export function Pointer({ x, y, isDown }: { x: number; y: number; isDown: boolean }) {
  return (
    <path
      transform={`translate(${x} ${y}) scale(${isDown ? 0.93 : 1.05})`}
      d="M0 0v15.2l3.6-3.3 2.5 5.7 2.7-1.2-2.5-5.5h5z"
      fill="#1c1c1e"
      stroke="#fff"
      strokeWidth={1.2}
      strokeLinejoin="round"
    />
  );
}

interface SettingsWindowProps {
  x: number;
  y: number;
  name: string;
  /** 行の右端に置くもの。右端の場所を受け取る */
  children: (end: number) => ReactNode;
}

export const SETTINGS_WIDTH = 290;

/** 設定の窓の、「撮影」の「画像」の1行。 */
export function SettingsWindow({ x, y, name, children }: SettingsWindowProps) {
  const { menu, settings } = useTexts();
  return (
    <>
      <Plate x={x} y={y} width={SETTINGS_WIDTH} height={122} rx={10} />
      <Dots x={x + 14} y={y + 15} />
      <text x={x + SETTINGS_WIDTH / 2} y={y + 19.5} fontWeight={600} textAnchor="middle">
        {menu.settings} › {settings.capture}
      </text>
      <text x={x + 16} y={y + 52} fontWeight={600}>
        {settings.image}
      </text>
      <rect
        x={x + 14}
        y={y + 62}
        width={SETTINGS_WIDTH - 28}
        height={40}
        rx={9}
        fill="var(--side)"
      />
      <text x={x + 26} y={y + 86.5}>
        {name}
      </text>
      {children(x + SETTINGS_WIDTH - 24)}
    </>
  );
}

/** ポップアップメニュー。`chosen` 番目に印を付け、`pointed` 番目の色を変える。 */
export function PopupMenu({
  right,
  y,
  items,
  pointed,
}: {
  right: number;
  y: number;
  items: string[];
  pointed: number;
}) {
  const width = Math.max(...items.map((item) => widthOf(item, 12))) + 44;
  const x = right - width;
  const row = (index: number) => y + 4 + index * MENU_ROW + (index === items.length - 1 ? 9 : 0);
  return (
    <>
      <Plate x={x} y={y} width={width} height={items.length * MENU_ROW + 17} rx={8} />
      <path d={`M${x + 12} ${row(items.length - 1) - 4.5}h${width - 24}`} stroke="var(--line)" />
      <rect
        x={x + 4}
        y={row(pointed)}
        width={width - 8}
        height={MENU_ROW}
        rx={5}
        fill="var(--action)"
      />
      {items.map((item, index) => (
        <g key={item} color={index === pointed ? "#fff" : "var(--ink)"}>
          {index === 0 && <Mark path={CHECK} x={x + 9} y={row(0) + 6} size={10} />}
          <text x={x + 24} y={row(index) + 15.5}>
            {item}
          </text>
        </g>
      ))}
    </>
  );
}

export const MENU_ROW = 22;
