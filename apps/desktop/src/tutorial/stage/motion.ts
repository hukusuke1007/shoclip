/** 絵は、時刻だけから決める。どの時刻でも同じ絵になるので、途中から見せたり、止めて確かめたりできる。 */

/** 動く絵 */
export interface Film {
  /** 1回りの長さ（秒） */
  length: number;
  /** 下の行ごとに、場面が始まる時刻と、動かさないときに見せる時刻 */
  cuts: { at: number; still: number }[];
}

const clamp = (value: number) => Math.min(1, Math.max(0, value));

export const mix = (from: number, to: number, at: number) => from + (to - from) * at;

/** `from` 秒から `to` 秒までに、0 から 1 へ進む。静かに始まり、静かに止まる。 */
export function go(t: number, from: number, to: number) {
  const at = clamp((t - from) / (to - from));
  return at < 0.5 ? 4 * at ** 3 : 1 - (-2 * at + 2) ** 3 / 2;
}

/** `from` 秒に現れ、`to` 秒に消える。見えている間は 1。 */
export const seen = (t: number, from: number, to: number, over = 0.22) =>
  Math.min(clamp((t - from) / over), clamp((to - t) / over));

/** 左右のハサミを交互に鳴らすときの、外へ開く角度。メニューバーのカニと同じ動き。 */
export function snap(t: number, from: number, to: number): [number, number] {
  const swing = Math.sin((t - from) * 9) * 9 * seen(t, from, to, 0.15);
  return [Math.max(0, swing), Math.max(0, -swing)];
}

/** 点滅するカーソルが、見えているところか。 */
export const isBlinkOn = (t: number) => Math.floor(t * 2.5) % 2 === 0;

let pen: CanvasRenderingContext2D | null = null;

/**
 * 絵の中の文の幅。言語で長さが変わるので、面の大きさを合わせる。
 * 公式サイトの HTML を書き出すときは、画面がないので測れない。
 */
export function widthOf(text: string, size: number, weight = 400) {
  if (typeof document !== "undefined") pen ??= document.createElement("canvas").getContext("2d");
  if (!pen) return 0;
  pen.font = `${weight} ${size}px system-ui`;
  return pen.measureText(text).width;
}

/** `⇧⌘F12` か `Ctrl+Shift+F12` を、キーごとに分ける。 */
export const keysOf = (shortcut: string) =>
  shortcut.includes("+") ? shortcut.split("+") : (shortcut.match(/[⌃⌥⇧⌘]|[^⌃⌥⇧⌘]+/gu) ?? []);
