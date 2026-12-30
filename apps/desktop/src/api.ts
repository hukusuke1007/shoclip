import { invoke } from "@tauri-apps/api/core";
import type { Language } from "./texts";

/** 保存先。`other` は、利用者が選んだフォルダ */
export type Folder = "desktop" | "movies" | "downloads" | "other";

/** Rust 側の `Service::handle` が返す設定 */
export interface Settings {
  format: "mp4" | "gif";
  rate: number;
  /** 今の形式で選べるフレームレート */
  rates: number[];
  imageFormat: "png" | "jpeg";
  folder: Folder;
  folderName: string;
  imageFolder: Folder;
  imageFolderName: string;
  shortcut: string;
  /** 録画のショートカットを macOS に登録できているか */
  hasShortcut: boolean;
  imageShortcut: string;
  hasImageShortcut: boolean;
  /** 初めのキーから変えてあるもの */
  changedShortcuts: Kind[];
  /** ⇧⌘4 を、macOS のスクリーンショットが使っているか */
  systemUsesKeys: boolean;
  opensAtLogin: boolean;
  /** `null` なら OS に合わせる */
  language: Language | null;
  /** 今出している言語 */
  shownLanguage: Language;
  /** 新しい版を自動で確認するか */
  checksUpdates: boolean;
  /** エージェントが MCP で撮ることを許しているか */
  allowsAgents: boolean;
  /** MCP の登録用のコマンド */
  commands: { agent: Agent; text: string }[];
  /** 撮ったら、使っているアプリの入力欄に添付するか */
  attaches: boolean;
  attachTo: AttachPlace[];
  /** 添付すると決めたのに、macOS の許可が足りないアプリ */
  lacksAttach: AttachPlace[];
  /** 許可を、システム設定で足す macOS か */
  addsByHand: boolean;
  version: string;
}

/** アプリの更新の様子 */
export interface Update {
  /** 自分を入れ替えられる形で動いているか */
  isSupported: boolean;
  phase: "idle" | "checking" | "installing";
  /** 見つけた、新しい版 */
  offer: string | null;
  /** 確認して、新しい版がなかった */
  isLatest: boolean;
  failure: "check-failed" | "update-failed" | "misplaced" | "busy" | null;
}

export type UpdateRequest = { type: "update" | "check-update" | "install-update" };

export type Agent = "claude" | "codex" | "agy" | "open-code" | "grok";

/** 添付できるアプリ */
export type AttachPlace = "t3-code" | "cmux" | "ghostty" | "grok-build" | "vs-code" | "slack";

export type Link = "github" | "x" | "license";

/** 撮るもの */
export type Kind = "video" | "image";

export interface Shortcut {
  control: boolean;
  option: boolean;
  shift: boolean;
  command: boolean;
  /** `KeyboardEvent.code` */
  key: string;
}

export type SettingsRequest =
  | { type: "settings" }
  | { type: "set-format"; format: Settings["format"] }
  | { type: "set-rate"; rate: number }
  | { type: "set-image-format"; format: Settings["imageFormat"] }
  | { type: "set-folder"; kind: Kind; folder: Exclude<Folder, "other"> }
  | { type: "pick-folder"; kind: Kind }
  | { type: "set-shortcut"; kind: Kind; shortcut: Shortcut }
  | { type: "reset-shortcut"; kind: Kind }
  | { type: "wait-for-keys"; waits: boolean }
  | { type: "set-login"; opens: boolean }
  | { type: "set-language"; language: Language | null }
  | { type: "set-check-updates"; checks: boolean }
  | { type: "set-agents"; allows: boolean }
  | { type: "set-attach"; attaches: boolean }
  | { type: "set-attach-to"; place: AttachPlace; attaches: boolean };

type PermissionRequest = { type: "ask-permission" | "reopen" | "later" };

export interface Refusal {
  reason:
    | "too-simple"
    | "used-by-system"
    | "unknown-key"
    | "used-by-other"
    | "not-registered"
    | "not-allowed"
    | "not-saved"
    | "login-refused";
  /** 断られたキー */
  tried?: string;
}

export const askSettings = (request: SettingsRequest) => invoke<Settings>("call", { request });
export const askPermission = (request: PermissionRequest) => invoke<null>("call", { request });

export const askUpdate = (request: UpdateRequest) => invoke<Update>("call", { request });
export const openLink = (link: Link) =>
  invoke<null>("call", { request: { type: "open-link", link } });

/** MCP の登録用のコマンドを、クリップボードに入れる。 */
export const copyCommand = (agent: Agent) =>
  invoke<null>("call", { request: { type: "copy-command", agent } });

/** 添付できるアプリの絵。この Mac に入っているものだけ。 */
export const askAppIcons = () =>
  invoke<{ place: AttachPlace; url: string }[]>("call", { request: { type: "app-icons" } });

/** システム設定の、添付の許可の画面を開く。 */
export const openAttachPermission = () =>
  invoke<null>("call", { request: { type: "allow-attach" } });

/** システム設定の、macOS のショートカットの画面を開く。 */
export const openKeyboard = () => invoke<null>("call", { request: { type: "open-keyboard" } });

/** 押したまま動かす間、窓を動かす。 */
export const carryWindow = () => invoke<null>("carry");

/** 窓の高さを、中身に合わせる。`ref` に渡す。 */
export function fitWindow(element: HTMLElement | null) {
  if (!element) return undefined;
  const observer = new ResizeObserver(() => {
    void invoke("fit", { height: element.getBoundingClientRect().height });
  });
  observer.observe(element);
  return () => observer.disconnect();
}
