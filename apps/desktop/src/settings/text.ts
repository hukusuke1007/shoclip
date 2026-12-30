import type { Refusal } from "../api";
import type { Texts } from "../texts";

/** 断られた後も使うショートカットと、効いているか */
export interface Keys {
  shortcut: string;
  works: boolean;
}

/** キーが断られた理由。ほかの設定なら `null` */
const keyText = (reason: Refusal["reason"], { refusal }: Texts) => {
  switch (reason) {
    case "too-simple":
      return refusal.tooSimple;
    case "used-by-system":
      return refusal.usedBySystem;
    case "unknown-key":
      return refusal.unknownKey;
    case "used-by-other":
      return refusal.usedByOther;
    case "not-registered":
      return refusal.notRegistered;
    default:
      return null;
  }
};

export function refusalText({ reason }: Refusal, { shortcut, works }: Keys, texts: Texts) {
  const why = keyText(reason, texts);
  if (why) {
    const now = works ? texts.refusal.stays : texts.refusal.broken;
    return `${why}\n${now.replace("{shortcut}", shortcut)}`;
  }
  return reason === "login-refused" ? texts.refusal.login : texts.refusal.notSaved;
}
