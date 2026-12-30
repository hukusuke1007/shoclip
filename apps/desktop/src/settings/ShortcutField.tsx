import { useState } from "react";
import type { Shortcut } from "../api";
import { useEventListener } from "../effects/useEventListener";
import { useTexts } from "../texts";

interface Props {
  /** `<id>-label` という名前の見出しと組にする */
  id: string;
  shortcut: string;
  /** 使えなかったキー。選び直すまで出しておく */
  refused?: string;
  /** 初めのキーに戻す。変えていなければ渡さない */
  onReset?: () => void;
  onWait: (waits: boolean) => void;
  onKeys: (keys: Shortcut) => void;
}

const MODIFIER = /^(Shift|Control|Alt|Meta)(Left|Right)$|^(CapsLock|Fn)$/;

export function ShortcutField({ id, shortcut, refused, onReset, onWait, onKeys }: Props) {
  const texts = useTexts();
  const [waits, setWaits] = useState(false);
  /** 変えた直後か。Esc で初めのキーに戻せる */
  const [isFresh, setIsFresh] = useState(false);

  const cancel = () => {
    setIsFresh(false);
    if (!waits) return;
    setWaits(false);
    onWait(false);
  };
  useEventListener("blur", cancel);
  useEventListener("keydown", (event) => {
    if (!waits) {
      if (event.code === "Escape" && isFresh && !refused) onReset?.();
      setIsFresh(false);
      return;
    }
    event.preventDefault();
    if (MODIFIER.test(event.code) || event.repeat) return;
    const { ctrlKey: control, altKey: option, shiftKey: shift, metaKey: command } = event;
    if (event.code === "Escape" && !(control || option || shift || command)) {
      cancel();
      return;
    }
    setWaits(false);
    setIsFresh(true);
    onKeys({ control, option, shift, command, key: event.code });
  });

  const label = waits ? texts.settings.pressKeys : (refused ?? shortcut);
  return (
    <div className="shortcut">
      {onReset && !waits && (
        <button
          type="button"
          className="reset"
          aria-label={texts.settings.reset}
          title={texts.settings.reset}
          onClick={onReset}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M3.2 2.6v3.2h3.2M3.4 5.6a5.2 5.2 0 1 1-.5 3.5" />
          </svg>
        </button>
      )}
      <button
        type="button"
        className={waits ? "keys waits" : refused ? "keys refused" : "keys"}
        aria-labelledby={`${id}-label ${id}`}
        id={id}
        onClick={(event) => {
          if (waits) return;
          // WebKit は、押したボタンにフォーカスを移さない。移さないと、ほかを押したことに気づけない。
          event.currentTarget.focus();
          setWaits(true);
          onWait(true);
        }}
        onBlur={cancel}
      >
        {label}
      </button>
    </div>
  );
}
