import type { Box } from "@app/tutorial/stage/parts";
import { useId } from "react";

interface SelectingProps {
  range: Box;
  /** 選び終えた割合 */
  at: number;
  windows: Box[];
}

/** 範囲をドラッグして選んでいる所。絵に背景がないので、窓の上だけを暗くする。 */
export function Selecting({ range, at, windows }: SelectingProps) {
  const id = useId();
  const { x, y } = range;
  const chosen = { x, y, width: range.width * at, height: range.height * at };
  const cross = `M${x + chosen.width - 10} ${y + chosen.height}h20m-10-10v20`;
  return (
    <>
      <mask id={id}>
        {windows.map((box) => (
          <rect key={box.x} {...box} rx={11} fill="#fff" />
        ))}
        <rect {...chosen} fill="#000" />
      </mask>
      <rect width="100%" height="100%" fill="#0a0e12" fillOpacity={0.42} mask={`url(#${id})`} />
      <rect {...chosen} fill="none" stroke="#fff" />
      <path d={cross} fill="none" stroke="#000" strokeWidth={3} />
      <path d={cross} fill="none" stroke="#fff" />
    </>
  );
}
