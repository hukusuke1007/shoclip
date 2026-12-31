import { HEIGHT, WIDTH } from "@app/tutorial/stage/parts";
import type { ReactNode, Ref } from "react";

interface StageProps {
  ref?: Ref<SVGSVGElement>;
  /** 先頭の、ページの幅いっぱいの絵か */
  isWide?: boolean;
  children: ReactNode;
}

/** 絵を描く面。行の絵の大きさは、アプリの使い方と同じ。 */
export const Stage = ({ ref, isWide = false, children }: StageProps) => (
  <svg
    ref={ref}
    className={isWide ? "stage story" : "stage"}
    viewBox={isWide ? "-1 -1 1122 524" : `0 0 ${WIDTH} ${HEIGHT}`}
    // 狭い画面では、絵を縮めずに、横を切って映す（story.css）。
    preserveAspectRatio="xMidYMid slice"
    aria-hidden="true"
  >
    {children}
  </svg>
);
