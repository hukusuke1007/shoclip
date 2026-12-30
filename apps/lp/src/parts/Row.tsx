import type { ReactNode } from "react";

interface RowProps {
  title: string;
  text?: ReactNode;
  /** 右に置く絵など */
  children: ReactNode;
}

/** 左に文、右に絵を置く行 */
export const Row = ({ title, text, children }: RowProps) => (
  <section className="row">
    <div>
      <h2>{title}</h2>
      {text && <p>{text}</p>}
    </div>
    <div>{children}</div>
  </section>
);
