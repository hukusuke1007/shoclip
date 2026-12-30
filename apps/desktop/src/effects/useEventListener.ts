import { useEffect, useEffectEvent } from "react";

/** 窓全体で起きることを、表示している間だけ受け取る。いつも最後に描画したときの `listener` を呼ぶ。 */
export function useEventListener<K extends keyof WindowEventMap>(
  type: K,
  listener: (event: WindowEventMap[K]) => void,
) {
  const onEvent = useEffectEvent(listener);
  useEffect(() => {
    const handle = (event: WindowEventMap[K]) => onEvent(event);
    addEventListener(type, handle);
    return () => removeEventListener(type, handle);
  }, [type]);
}
