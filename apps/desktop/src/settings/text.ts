import type { Refusal, Settings } from "../api";

type Keys = Pick<Settings, "shortcut" | "hasShortcut">;

const stays =
  (why: string) =>
  ({ shortcut, hasShortcut }: Keys) =>
    `${why}\n${hasShortcut ? `今は ${shortcut} のままです` : `今の ${shortcut} も効いていません`}`;
const notSaved = () => "設定を保存できませんでした";

const TEXT: Record<Refusal["reason"], (now: Keys) => string> = {
  "too-simple": stays("⇧⌘ や ⌥⌘ のように、2つ以上と組み合わせてください。"),
  "used-by-system": stays("macOS の録画が使っているキーです。"),
  "unknown-key": stays("英字、数字、F1〜F12 と組み合わせてください。"),
  "not-registered": stays("macOS に登録できないキーです。"),
  "login-refused": () => "macOS に断られました。システム設定の「ログイン項目」を確かめてください",
  "not-allowed": notSaved,
  "not-saved": notSaved,
};

/** `now` は、断られた後の設定 */
export const refusalText = ({ reason }: Refusal, now: Keys) => TEXT[reason](now);
