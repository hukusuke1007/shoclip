import { around, type Box, middle } from "@app/tutorial/stage/parts";
import type { ReactNode } from "react";

interface PaneProps {
  box: Box;
  /** ブラウザーの帯に出す場所 */
  url?: string;
  title?: string;
  children?: ReactNode;
}

/** 行の絵の窓。先頭の絵の窓より、少し小さい。 */
export function Pane({ box, url, title, children }: PaneProps) {
  const { x, y, width } = box;
  const { x: center } = middle(box);
  return (
    <>
      <Window box={box} />
      {url !== undefined && (
        <path
          d={`M${x} ${y + 32}v-21a11 11 0 0 1 11-11h${width - 22}a11 11 0 0 1 11 11v21z`}
          className="bar"
        />
      )}
      <g transform={`translate(${x} ${y}) scale(0.8)`}>
        <Lights x={0} y={0} />
      </g>
      {url && (
        <>
          <rect x={center - 90} y={y + 6} width={180} height={20} rx={5} className="place" />
          <text x={center} y={y + 20} fontSize={11} textAnchor="middle" className="sub">
            {url}
          </text>
        </>
      )}
      {title && (
        <text x={center} y={y + 20.5} fontSize={12.5} fontWeight={600} textAnchor="middle">
          {title}
        </text>
      )}
      <g fontSize={13}>{children}</g>
      <rect {...box} rx={11} className="edge" />
    </>
  );
}

/** 知らせの後ろの窓を薄くして、撮ったものを見分けられるようにする。 */
export const Veil = ({ box }: { box: Box }) => (
  <rect {...box} y={box.y + 32} height={box.height - 32} rx={9} className="veil" />
);

/** 窓の面。影は、ぼかすと描き直しが重いので、ずらした面を重ねて付ける。 */
export const Window = ({ box }: { box: Box }) => (
  <>
    <rect {...around(box, 4)} y={box.y + 3} rx={15} className="shade" />
    <rect {...around(box, 1.5)} y={box.y + 1.5} rx={12.5} className="shade" />
    <rect {...box} rx={11} className="window" />
  </>
);

/** 窓の左上のボタン */
export const Lights = ({ x, y }: { x: number; y: number }) =>
  ["#ff5f57", "#febc2e", "#28c840"].map((color, index) => (
    <circle key={color} cx={x + 20 + index * 20} cy={y + 20} r={6} fill={color} />
  ));

interface StepProps {
  x: number;
  y: number;
  isDone?: boolean;
  isCode?: boolean;
  children: ReactNode;
}

/** エージェントがしたことの1行 */
export const Step = ({ x, y, isDone = true, isCode = false, children }: StepProps) => (
  <>
    <circle cx={x + 4} cy={y - 4.5} r={3.5} className={isDone ? "dot is-done" : "dot"} />
    <text x={x + 18} y={y} fontSize={isCode ? 12.5 : 14} className={isCode ? "code" : undefined}>
      {children}
    </text>
  </>
);
