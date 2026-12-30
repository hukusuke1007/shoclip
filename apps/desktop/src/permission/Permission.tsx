import { useMutation } from "@tanstack/react-query";
import { useState } from "react";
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
      <svg className="app-icon" viewBox="-5.5 -7 31 31" aria-hidden="true">
        <path d="M14 6.5H6.5A1.5 1.5 0 0 0 5 8v1a1.5 1.5 0 0 0 1.5 1.5H15a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h10" />
      </svg>
      <div aria-live="polite">
        <h1>{hasAsked ? "ShoClip を開き直してください" : "画面収録を許可してください"}</h1>
        <p>
          {hasAsked
            ? "許可は、開き直した後から効きます。"
            : "「画面収録とシステムオーディオ録音」で、\nShoClip をオンにします。\n撮った動画を外へ送ることはありません。"}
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
