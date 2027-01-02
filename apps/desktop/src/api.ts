import { invoke } from "@tauri-apps/api/core";
import type { Language } from "./languages";
import { IS_LINUX } from "./os";

/** 保存先。`other` は、利用者が選んだフォルダ */
export type Folder = "desktop" | "movies" | "downloads" | "other";

/** 画面の明るさ */
export type Appearance = "light" | "dark";

/** Rust 側の `Service::handle` が返す設定 */
export interface Settings {
  format: "mp4" | "gif";
  rate: number;
  /** 今の形式で選べるフレームレート */
  rates: number[];
  /** 今の形式の長さの上限（分）。`null` なら制限なし */
  minutes: number | null;
  /** 今の形式で選べる上限 */
  lengths: (number | null)[];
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
  changedShortcuts: Purpose[];
  /** ⇧⌘4 を、macOS のスクリーンショットが使っているか */
  systemUsesKeys: boolean;
  trashShortcut: string;
  hasTrashShortcut: boolean;
  /** 画像を保存したら、音を鳴らすか */
  playsSound: boolean;
  /** 録画を始めたときと、動画を保存したときに、音を鳴らすか */
  playsVideoSound: boolean;
  /** 保存した知らせを、自動で閉じるまでの秒数。`null` なら閉じない */
  closesAfter: number | null;
  /** 選べる秒数 */
  closings: (number | null)[];
  opensAtLogin: boolean;
  /** `null` なら OS に合わせる */
  language: Language | null;
  /** 今出している言語 */
  shownLanguage: Language;
  /** `null` なら OS に合わせる */
  appearance: Appearance | null;
  /** 新しい版を自動で確認するか */
  checksUpdates: boolean;
  /** エージェントが MCP で撮ることを許しているか */
  allowsAgents: boolean;
  /** MCP の登録用のコマンド */
  commands: ({ agent: Agent } & Record<Scope, string>)[];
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

/** MCP を登録する範囲。すべてのプロジェクトか、1つのプロジェクト */
export type Scope = "user" | "project";

export type Link = "site" | "github" | "x" | "license";

/** 撮るもの */
export type Kind = "video" | "image";
/** ショートカットですること。`trash` は、撮った後の知らせのものをゴミ箱に入れる */
export type Purpose = Kind | "trash";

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
  | { type: "set-minutes"; minutes: number | null }
  | { type: "set-image-format"; format: Settings["imageFormat"] }
  | { type: "set-folder"; kind: Kind; folder: Exclude<Folder, "other"> }
  | { type: "pick-folder"; kind: Kind }
  | { type: "set-shortcut"; kind: Purpose; shortcut: Shortcut }
  | { type: "reset-shortcut"; kind: Purpose }
  | { type: "wait-for-keys"; waits: boolean }
  | { type: "set-sound"; kind: Kind; plays: boolean }
  | { type: "set-closing"; seconds: number | null }
  | { type: "set-login"; opens: boolean }
  | { type: "set-language"; language: Language | null }
  | { type: "set-appearance"; appearance: Appearance | null }
  | { type: "set-check-updates"; checks: boolean }
  | { type: "set-agents"; allows: boolean };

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

/** MCP の登録用のコマンドを、クリップボードに入れる、またはターミナルで実行する。 */
export const askCommand = (request: {
  type: "copy-command" | "run-command";
  agent: Agent;
  scope: Scope;
}) => invoke<null>("call", { request });

/** システム設定の、macOS のショートカットの画面を開く。 */
export const openKeyboard = () => invoke<null>("call", { request: { type: "open-keyboard" } });

/** 使い方の窓を開く、または閉じる。 */
export const showTutorial = () => invoke<null>("call", { request: { type: "show-tutorial" } });
export const closeTutorial = () => invoke<null>("call", { request: { type: "close-tutorial" } });

/** 押したまま動かす間、窓を動かす。 */
export const carryWindow = () => invoke<null>("carry");

/** 窓の高さを、中身に合わせる。`ref` に渡す。 */
export function fitWindow(element: HTMLElement | null) {
  if (!element) return undefined;
  const fit = () => void invoke("fit", { height: element.getBoundingClientRect().height });
  // Linux の WebView は、出していない窓の大きさの変化を知らせない。
  if (IS_LINUX) fit();
  const observer = new ResizeObserver(fit);
  observer.observe(element);
  return () => observer.disconnect();
}
