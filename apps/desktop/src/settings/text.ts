import type { Refusal } from "../api";

const stays = (why: string) => (now: string) => `${why}\n今は ${now} のままです`;
const notSaved = () => "設定を保存できませんでした";

const TEXT: Record<Refusal["reason"], (now: string) => string> = {
  "too-simple": stays("⇧⌘ や ⌥⌘ のように、2つ以上と組み合わせてください。"),
  "used-by-system": stays("macOS の録画が使っているキーです。"),
  "unknown-key": stays("英字、数字、F1〜F12 と組み合わせてください。"),
  "used-by-another": stays("ほかのアプリが使っているキーです。"),
  "login-refused": () => "macOS に断られました。システム設定の「ログイン項目」を確かめてください",
  "not-allowed": notSaved,
  "not-saved": notSaved,
};

/** `now` は、断られた後も効いているショートカット */
export const refusalText = ({ reason }: Refusal, now: string) => TEXT[reason](now);
