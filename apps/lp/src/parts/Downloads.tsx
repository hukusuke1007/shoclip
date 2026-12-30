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
  const { mac, x64, arm64 } = DOWNLOADS;
  const countLinux = () => count(`linux-${place}`);
  return (
    <>
      <div className="gets">
        <a className="get" href={mac} onClick={() => count(`mac-${place}`)}>
          {copy.get}
        </a>
        <a className="get" href={x64} onClick={countLinux}>
          {copy.getLinux}
        </a>
        {children}
      </div>
      <small>
        {copy.note}
        <br />
        {copy.noteLinux} ·{" "}
        <a href={x64} onClick={countLinux}>
          x64
        </a>{" "}
        /{" "}
        <a href={arm64} onClick={countLinux}>
          arm64
        </a>
      </small>
    </>
  );
}
