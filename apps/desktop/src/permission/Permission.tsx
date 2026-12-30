import { useMutation } from "@tanstack/react-query";
import { useState } from "react";
import icon from "../../app-icon.svg?no-inline";
import { askPermission, fitWindow } from "../api";
import { useEventListener } from "../effects/useEventListener";
import { IS_LINUX } from "../os";
import { useTexts } from "../texts";

interface Props {
  /** もう許可を頼んだか */
  asked: boolean;
}

export function Permission({ asked }: Props) {
  const { permission } = useTexts();
  const [hasAsked, setHasAsked] = useState(asked);
  const { mutate } = useMutation({ mutationFn: askPermission });
  const goOn = () => {
    // Linux では、許可がすぐに効き、この窓は Rust 側が閉じる。
    setHasAsked(!IS_LINUX);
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
        <h1>{hasAsked ? permission.reopen : permission.ask}</h1>
        <p>{hasAsked ? permission.reopenText : permission.askText}</p>
      </div>
      <div className="buttons">
        <button type="button" onClick={later}>
          {permission.later}
        </button>
        <button type="button" className="main" onClick={goOn}>
          {hasAsked ? permission.reopenButton : permission.open}
        </button>
      </div>
    </main>
  );
}
