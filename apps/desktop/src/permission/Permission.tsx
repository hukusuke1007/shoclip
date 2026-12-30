import { useMutation } from "@tanstack/react-query";
import { useState } from "react";
import { askPermission, fitWindow } from "../api";

export function Permission() {
  const [hasAsked, setHasAsked] = useState(false);
  const { mutate } = useMutation({ mutationFn: askPermission });
  const ask = () => {
    setHasAsked(true);
    mutate({ type: "ask-permission" });
  };

  return (
    <main className="ask" ref={fitWindow}>
      <svg className="app-icon" viewBox="-5.5 -7 31 31" aria-hidden="true">
        <path d="M14 6.5H6.5A1.5 1.5 0 0 0 5 8v1a1.5 1.5 0 0 0 1.5 1.5H15a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h10" />
      </svg>
      {hasAsked ? (
        <div>
          <h1>ShoClip を開き直してください</h1>
          <p>許可は、開き直した後から効きます。</p>
        </div>
      ) : (
        <div>
          <h1>画面収録を許可してください</h1>
          <p>
            「画面収録とシステムオーディオ録音」で、ShoClip をオンにします。
            <br />
            撮った動画を外へ送ることはありません。
          </p>
        </div>
      )}
      <div className="buttons">
        <button type="button" onClick={() => mutate({ type: "later" })}>
          あとで
        </button>
        {hasAsked ? (
          <button type="button" className="main" onClick={() => mutate({ type: "reopen" })}>
            開き直す
          </button>
        ) : (
          <button type="button" className="main" onClick={ask}>
            システム設定を開く
          </button>
        )}
      </div>
    </main>
  );
}
