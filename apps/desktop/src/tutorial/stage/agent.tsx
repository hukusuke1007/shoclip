import type { ReactNode } from "react";
import { useTexts } from "../../texts";
import { widthOf } from "./motion";
import { AppWindow, type Box, Fade, middle } from "./parts";

/** 打った文と、エージェントの答えの大きさ */
const LETTER = 11;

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

/** 題名の付いた、エージェントの窓 */
export function AgentWindow({ box, children }: { box: Box; children: ReactNode }) {
  const { agents } = useTexts();
  return (
    <>
      <AppWindow {...box} />
      <text x={middle(box).x} y={box.y + 18.5} fontWeight={600} textAnchor="middle">
        {agents.title}
      </text>
      {children}
    </>
  );
}

interface LineProps {
  /** 文の左端と、文字の下端 */
  x: number;
  y: number;
  opacity: number;
  isDone: boolean;
  isCode?: boolean;
  children: string;
}

/** エージェントの答えの1行 */
export function Line({ x, y, opacity, isDone, isCode, children }: LineProps) {
  return (
    <Fade opacity={opacity}>
      <circle cx={x - 14} cy={y - 4} r={3} fill={isDone ? "var(--ink)" : "var(--off)"} />
      <text x={x} y={y} fontSize={LETTER} className={isCode ? "code" : undefined}>
        {children}
      </text>
    </Fade>
  );
}
