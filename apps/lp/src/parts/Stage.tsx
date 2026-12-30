import { HEIGHT, WIDTH } from "@app/tutorial/stage/parts";
import type { ReactNode, Ref } from "react";

/** 絵を描く面。大きさはアプリの使い方と同じ。 */
export const Stage = ({ ref, children }: { ref?: Ref<SVGSVGElement>; children: ReactNode }) => (
  <svg ref={ref} className="stage" viewBox={`0 0 ${WIDTH} ${HEIGHT}`} aria-hidden="true">
    {children}
  </svg>
);
