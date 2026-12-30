import { createContext, Fragment, useContext } from "react";
import type en from "./copy/en.json";

/** 公式サイトの文。アプリの画面と同じ言葉（停止、コピー など）は、アプリの訳を使う。 */
export type Copy = typeof en;

const CopyContext = createContext<Copy | null>(null);
export const CopyProvider = CopyContext.Provider;

export function useCopy() {
  const copy = useContext(CopyContext);
  if (!copy) throw new Error("CopyProvider の中で使う");
  return copy;
}

/** 見出し。`|` で改行する。改行する所には、「、」を付けない。 */
export const Lines = ({ children }: { children: string }) =>
  children.split("|").map((line, index) => (
    <Fragment key={line}>
      {index > 0 && <br />}
      {line}
    </Fragment>
  ));
