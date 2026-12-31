import { useCopy } from "../copy";

/** 12月の、走った日と距離（km） */
export const RUNS = [
  [1, 6.2],
  [3, 8],
  [5, 12.1],
  [7, 5.1],
  [9, 7.4],
  [12, 14.3],
  [13, 4],
  [15, 6.5],
  [17, 8.2],
  [19, 16],
  [21, 5.3],
  [23, 7.1],
  [25, 6],
  [26, 10.4],
  [29, 8.8],
  [31, 21.1],
] as const;
export const DISTANCES = new Map<number, number>(RUNS);
export const TOTAL = Number(RUNS.reduce((sum, [, km]) => sum + km, 0).toFixed(1));
/** 吹き出しが切れる日 */
export const LAST = 31;

/** 1 km を 5:20 で走った時間 */
export function spent(km: number) {
  const all = Math.round(km * 320);
  const parts = [Math.floor(all / 3600), Math.floor(all / 60) % 60, all % 60];
  const [first, ...rest] = parts[0] ? parts : parts.slice(1);
  return [first, ...rest.map((part) => String(part).padStart(2, "0"))].join(":");
}

/** 日付と距離の書き方。小数点と、月日の順は、言語で変わる。 */
export function useNotation() {
  const { date, point } = useCopy().story;
  return {
    dateOf: (day: number) => date.replace("{day}", String(day)),
    lengthOf: (km: number) => `${String(km).replace(".", point)} km`,
  };
}
