import { useSyncExternalStore } from "react";

/** 見ている人の OS で変えるもの。キー、アプリの場所、録画するもの。 */
const MAC = {
  image: "⇧⌘6",
  video: "⇧⌘7",
  paste: "⌘V",
  app: "/Applications/ShoClip.app/Contents/MacOS/shoclip",
  target: '--window "MyApp"',
};
/** Linux 版は、窓を指定して撮れない（docs/LINUX.md）。 */
const LINUX: typeof MAC = {
  image: "Ctrl+Shift+6",
  video: "Ctrl+Shift+7",
  paste: "Ctrl+V",
  app: "/usr/bin/shoclip",
  target: "--region 0,0,640,720",
};

const read = () => (/Linux(?!; Android)/.test(navigator.userAgent) ? LINUX : MAC);
const subscribe = () => () => {};

/** 書き出した HTML では macOS のものを見せ、Linux で開いた人にだけ、後から差し替える。 */
export const useOs = () => useSyncExternalStore(subscribe, read, () => MAC);
