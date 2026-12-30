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
  onWait: (waits: boolean) => void;
  onKeys: (keys: Shortcut) => void;
}

const MODIFIER = /^(Shift|Control|Alt|Meta)(Left|Right)$|^(CapsLock|Fn)$/;

export function ShortcutField({ id, shortcut, refused, onWait, onKeys }: Props) {
  const texts = useTexts();
  const [waits, setWaits] = useState(false);

  const cancel = () => {
    if (!waits) return;
    setWaits(false);
    onWait(false);
  };
  useEventListener("blur", cancel);
  useEventListener("keydown", (event) => {
    if (!waits) return;
    event.preventDefault();
    if (MODIFIER.test(event.code) || event.repeat) return;
    const { ctrlKey: control, altKey: option, shiftKey: shift, metaKey: command } = event;
    if (event.code === "Escape" && !(control || option || shift || command)) {
      cancel();
      return;
    }
    setWaits(false);
    onKeys({ control, option, shift, command, key: event.code });
  });

  const label = waits ? texts.settings.pressKeys : (refused ?? shortcut);
  return (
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
  );
}
