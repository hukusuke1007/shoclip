/** 絵を描く面の大きさ。1 が、幅いっぱいに置いたときの 1px */
export interface View {
  width: number;
  height: number;
  /** 狭い画面で、縮めずに切って映す幅。`--pan` で、映す所を動かす */
  crop?: number;
}

/** 行の絵の長さと、動かさないときに見せる時刻（秒） */
export interface Short {
  length: number;
  still: number;
  view: View;
}

declare module "react" {
  interface CSSProperties {
    /** 狭い画面で、絵を横にずらす長さ */
    "--pan"?: string;
    /** 絵の縦横の比。広い画面と、狭い画面 */
    "--wide"?: string;
    "--narrow"?: string;
  }
}

export const clock = (t: number) => `0:0${Math.min(9, Math.floor(t))}`;
