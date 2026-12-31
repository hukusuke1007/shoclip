import { useSyncExternalStore } from "react";

// 初めの明るさと、OS に合わせることは、描く前に動く public/look.js が行う。
const root = () => document.documentElement;

function subscribeLook(notify: () => void) {
  const watch = new MutationObserver(notify);
  watch.observe(root(), { attributeFilter: ["data-look"] });
  return () => watch.disconnect();
}

/** 暗い画面か */
export const useIsDark = () =>
  useSyncExternalStore(
    subscribeLook,
    () => root().dataset.look === "dark",
    () => false,
  );

/** 明るさを選ぶ。次に来たときも、同じにする。 */
export function chooseLook(look: "light" | "dark") {
  root().dataset.look = look;
  try {
    localStorage.setItem("look", look);
  } catch {
    // 保存を禁じているブラウザーでは、このページだけで変える。
  }
}

const STILL = "(prefers-reduced-motion: reduce)";

function subscribeMotion(notify: () => void) {
  const query = matchMedia(STILL);
  query.addEventListener("change", notify);
  return () => query.removeEventListener("change", notify);
}

/** 絵を動かしてよいか */
export const useMoves = () =>
  useSyncExternalStore(
    subscribeMotion,
    () => !matchMedia(STILL).matches,
    () => true,
  );

const never = () => () => {};

/** ブラウザーで動いているか。書き出した HTML と、それを引き継ぐ間は false */
export const useIsLive = () =>
  useSyncExternalStore(
    never,
    () => true,
    () => false,
  );
