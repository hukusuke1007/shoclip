import { CHECK } from "@app/marks";
import { around, type Box, Fade, Mark } from "@app/tutorial/stage/parts";
import { useCopy } from "../copy";

/** 届く順に並べた、見本の通知 */
export const KINDS = ["comment", "review", "build"] as const;
type Kind = (typeof KINDS)[number];

const MARKS: Record<Kind, string> = {
  comment: "M2.5 3.5h11v7.5h-6l-3 2.6V11h-2z",
  review:
    "M1.6 8S4 3.8 8 3.8 14.4 8 14.4 8 12 12.2 8 12.2 1.6 8 1.6 8zM8 6.2a1.8 1.8 0 1 1 0 3.6 1.8 1.8 0 0 1 0-3.6z",
  build: CHECK,
};
const CLOSE = "M4 4l8 8M12 4l-8 8";

/** 大きさを変えないときの高さ */
export const TALL = 78;

interface ToastProps {
  kind: Kind;
  x: number;
  y: number;
  width: number;
  scale?: number;
  opacity?: number;
  /** 狭い画面の形。印と閉じるボタンを出さない */
  isPlain?: boolean;
  /** 閉じるボタンを押している */
  isClosing?: boolean;
}

/** 画面に出る通知。開発中のアプリの部品なので、ShoClip の色を使わない。 */
export function Toast({ kind, x, y, width, scale = 1, opacity = 1, ...rest }: ToastProps) {
  const { news } = useCopy();
  const { isPlain = false, isClosing = false } = rest;
  const box: Box = { x: 0, y: 0, width: width / scale, height: TALL };
  const left = isPlain ? 16 : 72;
  return (
    <Fade opacity={opacity}>
      <g transform={`translate(${x} ${y}) scale(${scale})`}>
        <rect {...around(box, 4)} y={0} rx={15} className="shade" />
        <rect {...around(box, 1.5)} y={0} rx={12.5} className="shade" />
        <rect {...box} rx={11} className="sheet" />
        {!isPlain && (
          <>
            <circle cx={38} cy={39} r={19} className="place" />
            <Mark path={MARKS[kind]} x={29} y={30} size={18} />
            {isClosing && <circle cx={box.width - 22} cy={22} r={13} className="found" />}
            <g className="faint">
              <Mark path={CLOSE} x={box.width - 29} y={15} size={14} />
            </g>
          </>
        )}
        <text x={left} y={34} fontSize={16} fontWeight={700}>
          {news[kind]}
        </text>
        <text x={left} y={57} fontSize={13.5} className="sub">
          {news[`${kind}Of`]}
        </text>
      </g>
    </Fade>
  );
}

interface SwitchesProps {
  x: number;
  y: number;
  width: number;
  /** 行の間 */
  step: number;
  count?: number;
  scale?: number;
}

/** 受け取る通知の種類 */
export function Switches({ x, y, width, step, count = 5, scale = 1 }: SwitchesProps) {
  const { news } = useCopy();
  const wide = width / scale;
  return news.kinds.slice(0, count).map((name, index) => (
    <g key={name} transform={`translate(${x} ${y + index * step}) scale(${scale})`}>
      {index > 0 && <path d={`M0 ${-step / scale / 2}h${wide}`} className="rule" />}
      <text y={5.5} fontSize={15.5}>
        {name}
      </text>
      <rect x={wide - 42} y={-12} width={42} height={24} rx={12} className="solid" />
      <circle cx={wide - 12} r={9} className="on-solid" />
    </g>
  ));
}

interface ButtonProps extends Box {
  children: string;
  isDown?: boolean;
  isMain?: boolean;
  size?: number;
}

/** 開発中のページのボタン */
export const Button = ({ children, isDown, isMain = true, size = 14, ...box }: ButtonProps) => (
  <g opacity={isDown ? 0.7 : 1}>
    <rect {...box} rx={8} className={isMain ? "solid" : "place"} />
    <text
      x={box.x + box.width / 2}
      y={box.y + box.height / 2 + size * 0.35}
      fontSize={size}
      fontWeight={600}
      textAnchor="middle"
      className={isMain ? "on-solid" : undefined}
    >
      {children}
    </text>
  </g>
);
