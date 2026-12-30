import type { Refusal } from "../api";

/** 断られた後も使うショートカットと、効いているか */
export interface Keys {
  shortcut: string;
  works: boolean;
}

const stays =
  (why: string) =>
  ({ shortcut, works }: Keys) =>
    `${why}\n${works ? `今は ${shortcut} のままです` : `今の ${shortcut} も効いていません`}`;
const notSaved = () => "設定を保存できませんでした";

const TEXT: Record<Refusal["reason"], (now: Keys) => string> = {
  "too-simple": stays("⇧⌘ や ⌥⌘ のように、2つ以上と組み合わせてください。"),
  "used-by-system": stays("macOS の録画が使っているキーです。"),
  "unknown-key": stays("英字、数字、F1〜F12 と組み合わせてください。"),
  "used-by-other": stays("もう片方のショートカットと同じキーです。"),
  "not-registered": stays("macOS に登録できないキーです。"),
  "login-refused": () => "macOS に断られました。システム設定の「ログイン項目」を確かめてください",
  "not-allowed": notSaved,
  "not-saved": notSaved,
};

export const refusalText = ({ reason }: Refusal, now: Keys) => TEXT[reason](now);
