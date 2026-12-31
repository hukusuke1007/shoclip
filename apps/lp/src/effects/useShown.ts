import { useEffect, useRef, useState } from "react";

/** 絵が見えている間だけ進み、`length` 秒で初めに戻る時計。見えなくなったら、次は初めから見せる。 */
export function useShown(length: number, runs: boolean) {
  const ref = useRef<SVGSVGElement>(null);
  const at = useRef(0);
  const [time, setTime] = useState(0);
  const play = (next: number) => {
    at.current = next;
    setTime(next);
  };
  useEffect(() => {
    if (!runs || !ref.current) return undefined;
    let [frame, last] = [0, 0];
    const tick = (now: number) => {
      // 別のタブから戻ったときに、飛ばさない。初めの now は、last より前のことがある。
      const passed = Math.min(0.1, Math.max(0, now - last) / 1000);
      at.current = (at.current + passed) % length;
      last = now;
      setTime(at.current);
      frame = requestAnimationFrame(tick);
    };
    const watch = new IntersectionObserver(
      ([{ intersectionRatio }]) => {
        cancelAnimationFrame(frame);
        if (intersectionRatio === 0) {
          at.current = 0;
          setTime(0);
        }
        if (intersectionRatio < 0.5) return;
        last = performance.now();
        frame = requestAnimationFrame(tick);
      },
      { threshold: [0, 0.5] },
    );
    watch.observe(ref.current);
    return () => {
      watch.disconnect();
      cancelAnimationFrame(frame);
    };
  }, [length, runs]);
  return [ref, time, play] as const;
}
