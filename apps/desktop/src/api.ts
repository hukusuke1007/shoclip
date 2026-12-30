import { invoke } from "@tauri-apps/api/core";

/** Rust 側の `Service::handle` が返す設定 */
export interface Settings {
  format: "mp4" | "gif";
  rate: number;
  /** 今の形式で選べるフレームレート */
  rates: number[];
  folder: "desktop" | "movies" | "downloads" | "other";
  folderName: string;
  shortcut: string;
  /** ショートカットを macOS に登録できているか */
  hasShortcut: boolean;
  opensAtLogin: boolean;
}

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
  | { type: "set-folder"; folder: Exclude<Settings["folder"], "other"> }
  | { type: "pick-folder" }
  | { type: "set-shortcut"; shortcut: Shortcut }
  | { type: "wait-for-keys"; waits: boolean }
  | { type: "set-login"; opens: boolean };

type PermissionRequest = { type: "ask-permission" | "reopen" | "later" };

export interface Refusal {
  reason:
    | "too-simple"
    | "used-by-system"
    | "unknown-key"
    | "used-by-another"
    | "not-allowed"
    | "not-saved"
    | "login-refused";
  /** 断られたキー */
  tried?: string;
}

export const askSettings = (request: SettingsRequest) => invoke<Settings>("call", { request });
export const askPermission = (request: PermissionRequest) => invoke<null>("call", { request });

/** 窓の高さを、中身に合わせる。`ref` に渡す。 */
export function fitWindow(element: HTMLElement | null) {
  if (!element) return undefined;
  const observer = new ResizeObserver(() => {
    void invoke("fit", { height: element.getBoundingClientRect().height });
  });
  observer.observe(element);
  return () => observer.disconnect();
}
