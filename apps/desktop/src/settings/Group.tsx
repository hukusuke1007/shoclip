import { type ReactNode, useId } from "react";

interface Props {
  title?: string;
  /** 見出しの右端に置くもの */
  aside?: ReactNode;
  children: ReactNode;
}

/** 関係のある行を、1つの箱にまとめる。 */
export function Group({ title, aside, children }: Props) {
  const id = useId();
  return (
    <section aria-labelledby={title && id}>
      {title && (
        <div className="title">
          <h2 id={id}>{title}</h2>
          {aside}
        </div>
      )}
      <div className="group">{children}</div>
    </section>
  );
}
