import { useTexts } from "@app/texts";
import { keysOf } from "@app/tutorial/stage/motion";
import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { useShown } from "../effects/useShown";
import { KEYS, STORY, Story } from "../films/Story";
import { useMoves } from "../look";
import { Stage } from "./Stage";

/** 先頭の絵。下の行を押すと、その場面から見せる。 */
export function Film() {
  const copy = useCopy();
  const { tutorial } = useTexts();
  const moves = useMoves();
  const [ref, clock, play] = useShown(STORY.length, moves);
  const time = moves ? clock : Math.max(clock, STORY.cuts[0].still);
  const now = STORY.cuts.findLastIndex(({ at }) => time >= at);
  const cuts: [string, ReactNode][] = [
    [copy.image, <Keys key="image" shortcut={KEYS.image} />],
    [copy.video, <Keys key="video" shortcut={KEYS.video} />],
    [tutorial.give, tutorial.drag],
    [copy.check, "MCP"],
  ];
  return (
    <div>
      <Stage ref={ref}>
        <Story t={time} />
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
    </div>
  );
}

const Keys = ({ shortcut }: { shortcut: string }) =>
  keysOf(shortcut).map((key) => <kbd key={key}>{key}</kbd>);
