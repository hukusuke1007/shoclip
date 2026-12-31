import type { CSSProperties, ReactNode, Ref } from "react";
import type { View } from "../films/parts";

interface StageProps {
  ref?: Ref<SVGSVGElement>;
  view: View;
  children: ReactNode;
}

/** 絵を描く面 */
export function Stage({ ref, view: { width, height, crop }, children }: StageProps) {
  const shape: CSSProperties = {
    "--wide": `${width} / ${height}`,
    "--narrow": `${crop ?? width} / ${height}`,
  };
  return (
    <svg
      ref={ref}
      className={crop ? "stage story is-cropped" : "stage story"}
      style={shape}
      viewBox={`-1 -1 ${width} ${height}`}
      // 狭い画面では、絵を縮めずに、横を切って映す（story.css）。
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}
