import { useTexts } from "../../texts";
import { widthOf } from "./motion";
import { around, type Box, HEIGHT, WIDTH } from "./parts";

/** 範囲をドラッグして選んでいる所。`at` は、選び終えた割合 */
export function Selection({ range, at }: { range: Box; at: number }) {
  const { x, y } = range;
  const [width, height] = [range.width * at, range.height * at];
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

/** 停止ボタンの場所。文字の長さで、幅が変わる。 */
export function stopBox(range: Box, label: string): Box {
  const width = widthOf(label, 12, 500) + 31;
  return {
    x: range.x + range.width - 1 - width,
    y: range.y + range.height + 10,
    width,
    height: 22,
  };
}

const CARRY = "M8 1v14M1 8h14M6 3l2-2 2 2M6 13l2 2 2-2M3 6 1 8l2 2M13 6l2 2-2 2";

/** 録画している範囲の赤い枠と、停止ボタン */
export function Recording({ range, time, isDown }: { range: Box; time: string; isDown: boolean }) {
  const { screen } = useTexts();
  const stop = stopBox(range, screen.stop);
  const bar = { x: stop.x - 62, y: stop.y - 3, width: stop.width + 65, height: 28 };
  return (
    <>
      <rect {...around(range, 1.5)} rx={2} fill="none" stroke="var(--record)" strokeWidth={2} />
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
          {time}
        </text>
        <rect {...stop} rx={6} fill={isDown ? "#b92015" : "#d42a1e"} />
        <rect x={stop.x + 8} y={stop.y + 7} width={8} height={8} rx={1.5} fill="#fff" />
        <text x={stop.x + 22} y={stop.y + 15.2} fontWeight={500}>
          {screen.stop}
        </text>
      </g>
    </>
  );
}

/** エージェントが撮っている範囲のかど */
export function Corners({ x, y, width, height }: Box) {
  const [right, bottom] = [x + width, y + height];
  return (
    <path
      className="corners"
      d={`M${x} ${y + 12}v-12h12M${right - 12} ${y}h12v12M${right} ${bottom - 12}v12h-12M${x + 12} ${bottom}h-12v-12`}
    />
  );
}
