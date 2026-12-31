import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { DOWNLOADS } from "../site";
import { Apple, Linux } from "./icons";

const { mac, x64, arm64 } = DOWNLOADS;

/** ダウンロードのボタン。`children` は、並べて置くほかのボタン。 */
export function Downloads({ children }: { children?: ReactNode }) {
  const copy = useCopy();
  return (
    <div className="gets">
      <a className="get" href={mac}>
        <Apple />
        {copy.get}
      </a>
      <a className="get" href={x64}>
        <Linux />
        {copy.getLinux}
      </a>
      {children}
    </div>
  );
}

/** 対応する OS と、arm64 のリンク */
export function Needs() {
  const copy = useCopy();
  return (
    <small>
      {copy.note}
      <br />
      {copy.noteLinux} · <a href={x64}>x64</a> / <a href={arm64}>arm64</a>
    </small>
  );
}
