import { carryWindow } from "../api";
import { useEventListener } from "./useEventListener";

/** `data-carry` を付けた所の、部品のない場所をつかむと、窓が動くようにする。 */
export function useCarry() {
  useEventListener("mousedown", (event) => {
    if (event.button !== 0 || !(event.target instanceof Element)) return;
    if (event.target.hasAttribute("data-carry")) void carryWindow();
  });
}
