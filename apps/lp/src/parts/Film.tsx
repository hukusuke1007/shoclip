import { useTexts } from "@app/texts";
import { keysOf } from "@app/tutorial/stage/motion";
import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { useShown } from "../effects/useShown";
import { STORY, Story } from "../films/Story";
import { useIsLive, useMoves } from "../look";
import { useOs } from "../os";
import { Stage } from "./Stage";

/** 先頭の絵。下の行を押すと、その場面から見せる。 */
export function Film() {
  const copy = useCopy();
  const { tutorial } = useTexts();
  const keys = useOs();
  const moves = useMoves();
  const isLive = useIsLive();
  const [ref, clock, play] = useShown(STORY.length, moves);
  const time = moves ? clock : Math.max(clock, STORY.cuts[0].still);
  const now = STORY.cuts.findLastIndex(({ at }) => time >= at);
  const cuts: [string, ReactNode][] = [
    [copy.video, <Keys key="video" shortcut={keys.video} />],
    [tutorial.give, tutorial.drag],
    [copy.check, "MCP"],
  ];
  return (
    <>
      <Stage ref={ref} view={STORY.view}>
        <Story t={time} canMeasure={isLive} />
      </Stage>
      <div className="cuts">
        {cuts.map(([label, value], index) => (
          <button
            key={label}
            type="button"
            aria-current={index === now ? "true" : undefined}
            onClick={() => play(moves ? STORY.cuts[index].at : STORY.cuts[index].still)}
          >
            <span>{label}</span>
            <span>{value}</span>
          </button>
        ))}
      </div>
    </>
  );
}

const Keys = ({ shortcut }: { shortcut: string }) =>
  keysOf(shortcut).map((key) => <kbd key={key}>{key}</kbd>);
