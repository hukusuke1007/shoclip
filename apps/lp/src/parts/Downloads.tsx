import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { DOWNLOADS } from "../site";

/** ダウンロードのボタンと、対応する OS。`children` は、並べて置くほかのボタン。 */
export function Downloads({ children }: { children?: ReactNode }) {
  const copy = useCopy();
  const { mac, x64, arm64 } = DOWNLOADS;
  return (
    <>
      <div className="gets">
        <a className="get" href={mac}>
          {copy.get}
        </a>
        <a className="get" href={x64}>
          {copy.getLinux}
        </a>
        {children}
      </div>
      <small>
        {copy.note}
        <br />
        {copy.noteLinux} · <a href={x64}>x64</a> / <a href={arm64}>arm64</a>
      </small>
    </>
  );
}
