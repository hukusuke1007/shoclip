import type { ReactNode } from "react";
import { useShown } from "../effects/useShown";
import type { Short as ShortFilm } from "../films/parts";
import { useMoves } from "../look";
import { Stage } from "./Stage";

interface ShortProps {
  film: ShortFilm;
  children: (t: number) => ReactNode;
}

/** 行の絵。見えている間だけ動かす。 */
export function Short({ film: { length, still, view }, children }: ShortProps) {
  const moves = useMoves();
  const [ref, time] = useShown(length, moves);
  return (
    <Stage ref={ref} view={view}>
      {children(moves ? time : still)}
    </Stage>
  );
}
