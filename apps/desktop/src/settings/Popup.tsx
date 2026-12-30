import { Fragment } from "react";

export interface Choice<T extends string> {
  value: T;
  text: string;
  /** 前に区切り線を入れる */
  isApart?: boolean;
  /** 入りきらないとき、後ろを残して省く */
  isPath?: boolean;
}

interface Props<T extends string> {
  id: string;
  value: T;
  choices: Choice<T>[];
  onChange: (value: T) => void;
}

/** macOS のポップアップボタン。押すと、本物のメニューが開く。 */
export function Popup<T extends string>({ id, value, choices, onChange }: Props<T>) {
  const now = choices.find((one) => one.value === value);
  return (
    <span className="popup">
      {/* 選択肢の部品は、一番長い項目の幅になる。選んだ文だけを見せ、部品は透明にして重ねる。 */}
      <span aria-hidden="true" className={now?.isPath ? "path" : undefined}>
        <bdi>{now?.text}</bdi>
      </span>
      <select
        id={id}
        value={value}
        title={now?.isPath ? now.text : undefined}
        onChange={(event) => {
          const chosen = choices.find((one) => one.value === event.target.value);
          if (chosen) onChange(chosen.value);
        }}
      >
        {choices.map((one) => (
          <Fragment key={one.value}>
            {one.isApart && <hr />}
            <option value={one.value}>{one.text}</option>
          </Fragment>
        ))}
      </select>
      <svg viewBox="1 0 8 14" aria-hidden="true">
        <path d="M2 5l3-3 3 3M2 9l3 3 3-3" />
      </svg>
    </span>
  );
}
