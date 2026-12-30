import { useEffect, useState } from "react";

/** 0 から `length` 秒までを繰り返す時計と、好きな時刻から始め直す関数。`runs` でなければ、進まない。 */
export function useClock(length: number, first: number, runs: boolean) {
  // 同じ時刻から始め直したことも分かるように、包んで持つ。
  const [start, setStart] = useState({ at: first });
  const [time, setTime] = useState(first);
  useEffect(() => {
    if (!runs) return undefined;
    let began: number | undefined;
    let frame = 0;
    const tick = (now: number) => {
      began ??= now - start.at * 1000;
      setTime(((now - began) / 1000) % length);
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [length, runs, start]);

  const play = (at: number) => {
    setStart({ at });
    setTime(at);
  };
  return [time, play] as const;
}
