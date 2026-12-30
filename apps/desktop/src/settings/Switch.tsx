import type { ReactNode } from "react";

interface Props {
  isOn: boolean;
  onChange: (isOn: boolean) => void;
  children: ReactNode;
}

/** 右端に切り替えのある1行。行のどこを押しても変わる。 */
export function Switch({ isOn, onChange, children }: Props) {
  return (
    <label className="row">
      <span className="name">{children}</span>
      <input
        type="checkbox"
        className="switch"
        checked={isOn}
        onChange={(event) => onChange(event.target.checked)}
      />
    </label>
  );
}
