import type { ReactNode } from "react";
import { useCopy } from "../copy";
import { type Button, DOWNLOADS } from "../site";

interface DownloadsProps {
  /** ページの中の場所。どのボタンが押されたかを数えるのに使う */
  place: "hero" | "end";
  /** 並べて置く、ほかのボタン */
  children?: ReactNode;
}

/** 押された回数を数える。送るのは、ボタンの名前とページの言語だけ。 */
const count = (button: Button) =>
  navigator.sendBeacon("/api/download", `${button} ${document.documentElement.lang}`);

/** ダウンロードのボタンと、対応する OS */
export function Downloads({ place, children }: DownloadsProps) {
  const copy = useCopy();
  const { mac, linux } = DOWNLOADS;
  return (
    <>
      <div className="gets">
        <a className="get" href={mac} onClick={() => count(`mac-${place}`)}>
          {copy.get}
        </a>
        {linux && (
          <a className="get" href={linux} onClick={() => count(`linux-${place}`)}>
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
