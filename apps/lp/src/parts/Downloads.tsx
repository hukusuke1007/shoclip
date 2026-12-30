import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { DOWNLOADS } from "../site";

/** ダウンロードのボタンと、対応する OS。`children` は、並べて置くほかのボタン。 */
export function Downloads({ children }: { children?: ReactNode }) {
  const copy = useCopy();
  const { mac, linux } = DOWNLOADS;
  return (
    <>
      <div className="gets">
        <a className="get" href={mac}>
          {copy.get}
        </a>
        {linux && (
          <a className="get" href={linux}>
            {copy.getLinux}
          </a>
        )}
        {children}
      </div>
      <small>
        {copy.note}
        {!linux && (
          <>
            <br />
            {copy.linuxSoon}
          </>
        )}
      </small>
    </>
  );
}
