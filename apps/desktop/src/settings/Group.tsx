import { type ReactNode, useId } from "react";

/** 16×16 の線画 */
const MARKS = {
  image:
    "M3.5 3h9A1.5 1.5 0 0 1 14 4.5v7a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 2 11.5v-7A1.5 1.5 0 0 1 3.5 3M2.3 11.8 6 8.2l2.6 2.5L10.5 9l3.2 2.8M10.6 6.2v.01",
  video:
    "M3.2 4.2h5.6A1.5 1.5 0 0 1 10.3 5.7v4.6a1.5 1.5 0 0 1-1.5 1.5H3.2a1.5 1.5 0 0 1-1.5-1.5V5.7a1.5 1.5 0 0 1 1.5-1.5M10.3 7.3l3.9-2.2v5.8l-3.9-2.2",
  trash: "M2.4 4.3h11.2M6 4.3V2.4h4v1.9M3.7 4.3l.7 9.5h7.2l.7-9.5",
};

interface Props {
  title?: string;
  mark?: keyof typeof MARKS;
  /** 見出しの右端に置くもの */
  aside?: ReactNode;
  children: ReactNode;
}

/** 関係のある行を、1つの箱にまとめる。 */
export function Group({ title, mark, aside, children }: Props) {
  const id = useId();
  return (
    <section aria-labelledby={title && id}>
      {title && (
        <div className="title">
          {mark && (
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d={MARKS[mark]} />
            </svg>
          )}
          <h2 id={id}>{title}</h2>
          {aside}
        </div>
      )}
      <div className="group">{children}</div>
    </section>
  );
}
