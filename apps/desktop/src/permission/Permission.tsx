import { useMutation } from "@tanstack/react-query";
import { useState } from "react";
import icon from "../../app-icon.svg?no-inline";
import { askPermission, fitWindow } from "../api";
import { useEventListener } from "../effects/useEventListener";

interface Props {
  /** もう許可を頼んだか */
  asked: boolean;
}

export function Permission({ asked }: Props) {
  const [hasAsked, setHasAsked] = useState(asked);
  const { mutate } = useMutation({ mutationFn: askPermission });
  const goOn = () => {
    setHasAsked(true);
    mutate({ type: hasAsked ? "reopen" : "ask-permission" });
  };
  const later = () => mutate({ type: "later" });
  // macOS の案内と同じキーで押せるようにする。初めの設定の macOS では、Tab でボタンに移れない。
  useEventListener("keydown", (event) => {
    if (event.repeat) return;
    if (event.key === "Escape") later();
    if (event.key === "Enter" && !(event.target instanceof HTMLButtonElement)) goOn();
  });

  return (
    <main className="ask" ref={fitWindow}>
      <img className="app-icon" src={`${icon}#svgView(viewBox(100,100,824,824))`} alt="" />
      <div aria-live="polite">
        <h1>{hasAsked ? "ShoClip を開き直してください" : "画面収録を許可してください"}</h1>
        <p>
          {hasAsked
            ? "許可は、開き直した後から効きます。"
            : "「画面収録とシステムオーディオ録音」で、\nShoClip をオンにします。\n撮ったものを外へ送ることはありません。"}
        </p>
      </div>
      <div className="buttons">
        <button type="button" onClick={later}>
          あとで
        </button>
        <button type="button" className="main" onClick={goOn}>
          {hasAsked ? "開き直す" : "システム設定を開く"}
        </button>
      </div>
    </main>
  );
}
