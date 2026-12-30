import { useEffect, useRef, useState } from "react";

/**
 * 見えたときに、0 から `length` 秒まで1度だけ進む時計。
 * 動かさないときと、JavaScript が動く前の HTML では、終わりの `length` にしておく。
 */
export function useOnce(length: number, runs: boolean) {
  const ref = useRef<HTMLElement>(null);
  const [time, setTime] = useState(length);
  useEffect(() => {
    if (!runs || !ref.current) return undefined;
    let frame = 0;
    const watch = new IntersectionObserver(
      ([{ isIntersecting }]) => {
        if (!isIntersecting) {
          setTime(0);
          return;
        }
        watch.disconnect();
        const began = performance.now();
        const tick = (now: number) => {
          const t = Math.max(0, (now - began) / 1000);
          setTime(Math.min(length, t));
          if (t < length) frame = requestAnimationFrame(tick);
        };
        frame = requestAnimationFrame(tick);
      },
      { threshold: 0.35 },
    );
    watch.observe(ref.current);
    return () => {
      watch.disconnect();
      cancelAnimationFrame(frame);
    };
  }, [length, runs]);
  return [ref, runs ? time : length] as const;
}
