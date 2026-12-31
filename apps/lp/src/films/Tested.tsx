import { go, mix } from "@app/tutorial/stage/motion";
import { type Box, Fade } from "@app/tutorial/stage/parts";
import { useCopy } from "../copy";
import { Pane } from "./Pane";
import { Button, KINDS, Switches, TALL, Toast } from "./Toast";

export const PAGE: Box = { x: 540, y: 0.5, width: 580, height: 464 };
const LEFT = PAGE.x + 28;
const PANEL: Box = { x: PAGE.x + 206, y: 98, width: 354, height: 346 };
const SEND: Box = { x: PANEL.x + 12, y: PANEL.y + 296, width: 178, height: 38 };
const CLEAR: Box = { ...SEND, x: PANEL.x + PANEL.width - 128, width: 116 };

/** 通知の大きさと、並ぶ間 */
const SCALE = 0.84;
const STEP = TALL * SCALE + 10;

/** テストが、送るボタンを押す時刻、2つ目を閉じる時刻、すべて消す時刻 */
const SENDS = [3, 3.4, 3.8];
const [CLOSES, CLEARS] = [5.3, 7.3];
const isPressed = (t: number, at: number) => t > at - 0.12 && t < at + 0.08;

/** テストが操作するページ。通知を3つ送り、1つを閉じ、残りをすべて消す。 */
export function Tested({ t }: { t: number }) {
  const { news, tests } = useCopy();
  const isEmpty = 1 - go(t, SENDS[0], SENDS[0] + 0.2) + go(t, CLEARS + 0.35, CLEARS + 0.6);
  return (
    <Pane box={PAGE} url="localhost:5173/notifications">
      <text x={LEFT} y={76} fontSize={20} fontWeight={700}>
        {news.title}
      </text>
      <Switches x={LEFT} y={PANEL.y + 26} width={158} step={56} scale={0.9} />
      <rect {...PANEL} rx={12} className="bar" />
      <Fade opacity={isEmpty}>
        <text x={PANEL.x + PANEL.width / 2} y={PANEL.y + 150} textAnchor="middle" className="sub">
          {tests.none}
        </text>
      </Fade>
      <Button {...SEND} size={13} isDown={SENDS.some((at) => isPressed(t, at))}>
        {news.send}
      </Button>
      <Fade opacity={1 - isEmpty}>
        <Button {...CLEAR} size={13} isMain={false} isDown={isPressed(t, CLEARS)}>
          {tests.clear}
        </Button>
      </Fade>
      {KINDS.map((kind, index) => {
        const come = go(t, SENDS[index] + 0.05, SENDS[index] + 0.35);
        const leave = index === 1 ? CLOSES : CLEARS;
        const up = index === 2 ? go(t, CLOSES + 0.15, CLOSES + 0.5) : 0;
        return (
          <Toast
            key={kind}
            kind={kind}
            x={PANEL.x + 12 + mix(24, 0, come)}
            y={PANEL.y + 12 + (index - up) * STEP}
            width={PANEL.width - 24}
            scale={SCALE}
            opacity={come - go(t, leave, leave + 0.25)}
            isClosing={index === 1 && isPressed(t, CLOSES)}
          />
        );
      })}
    </Pane>
  );
}
