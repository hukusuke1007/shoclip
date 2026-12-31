import type { ReactNode } from "react";

interface RowProps {
  title: string;
  text?: ReactNode;
  /** 絵がなく、高さの低い行か */
  isLow?: boolean;
  /** 右に置く絵など */
  children: ReactNode;
}

/** 左に文、右に絵を置く行 */
export const Row = ({ title, text, isLow = false, children }: RowProps) => (
  <section className={isLow ? "row is-low" : "row"}>
    <div>
      <h2>{title}</h2>
      {text && <p>{text}</p>}
    </div>
    <div>{children}</div>
  </section>
);
