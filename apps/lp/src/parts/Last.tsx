import { go, mix, snap } from "@app/tutorial/stage/motion";
import { Crab } from "@app/tutorial/stage/parts";
import type { CSSProperties } from "react";
import { Lines, useCopy } from "../copy";
import { useOnce } from "../effects/useOnce";
import { useMoves } from "../look";
import { REPOSITORY } from "../site";
import { Downloads, Needs } from "./Downloads";
import { GitHub } from "./icons";

/** 範囲を選び終える時刻、カニが差し出し終える時刻、ハサミを鳴らし終える時刻 */
const [PICKED, HELD, END] = [0.85, 1.45, 2.4];

/** 締め。範囲を選んで撮ると、カニがダウンロードを差し出す。 */
export function Last() {
  const copy = useCopy();
  const [ref, t] = useOnce(END, useMoves());
  const rise = go(t, PICKED, HELD);
  const isPicking = t < PICKED;
  const card: CSSProperties = {
    transform: `translateY(${mix(14, 0, rise)}px)`,
    // Tab で移ってきたときにも見えるように、場所は残す。
    opacity: isPicking ? 0 : undefined,
  };
  return (
    <section className="last" ref={ref}>
      <div className="card" style={card}>
        <h2>
          <Lines>{copy.last}</Lines>
        </h2>
        <p>{copy.lastText}</p>
        <Downloads>
          <a className="get source" href={REPOSITORY}>
            <GitHub />
            {copy.source}
          </a>
        </Downloads>
        <Needs />
      </div>
      <svg
        className="holder"
        viewBox="0.6 0.4 22.8 20.9"
        aria-hidden="true"
        style={{ transform: `translateY(${mix(105, 0, rise)}%)` }}
      >
        <Crab
          x={0}
          y={0}
          size={24}
          fill="#fff"
          face="#1c1c1e"
          edge="#1c1c1e"
          turn={snap(t, HELD, END)}
        />
      </svg>
      {isPicking && <Pick at={go(t, 0.1, PICKED - 0.1)} />}
    </section>
  );
}

const CROSS = "M0 10.5h21M10.5 0v21";

/** 左上から広げていく、撮る範囲 */
const Pick = ({ at }: { at: number }) => (
  <div className="field">
    <div className="pick" style={{ width: `${at * 100}%`, height: `${at * 100}%` }}>
      <svg viewBox="0 0 21 21" aria-hidden="true">
        <path d={CROSS} stroke="#000" strokeWidth={3} />
        <path d={CROSS} stroke="#fff" />
      </svg>
    </div>
  </div>
);
