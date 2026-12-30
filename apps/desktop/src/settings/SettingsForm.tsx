import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import {
  askSettings,
  fitWindow,
  type Refusal,
  type Settings,
  type SettingsRequest,
  type Shortcut,
} from "../api";
import { type Choice, Popup } from "./Popup";
import { ShortcutField } from "./ShortcutField";
import { refusalText } from "./text";

type Type = SettingsRequest["type"];
type FolderChoice = Settings["folder"] | "pick";

const FORMATS: Choice<Settings["format"]>[] = [
  { value: "mp4", text: "MP4" },
  { value: "gif", text: "GIF" },
];
const FOLDERS: Choice<FolderChoice>[] = [
  { value: "desktop", text: "デスクトップ" },
  { value: "movies", text: "ムービー" },
  { value: "downloads", text: "ダウンロード" },
];
const PICK: Choice<FolderChoice> = { value: "pick", text: "その他…", isApart: true };

export function SettingsForm() {
  const client = useQueryClient();
  const { data: settings } = useQuery({
    queryKey: ["settings"],
    queryFn: () => askSettings({ type: "settings" }),
  });
  // 続けて変えると、`useMutation` は最後の頼みの結果しか持たない。先の頼みが断られたことも見せる。
  const [refused, setRefused] = useState<{ type: Type; refusal: Refusal } | null>(null);
  const handlers = {
    mutationFn: askSettings,
    onSuccess: (next: Settings) => client.setQueryData(["settings"], next),
    onError: (refusal: Refusal, { type }: SettingsRequest) => setRefused({ type, refusal }),
  };
  const change = useMutation<Settings, Refusal, SettingsRequest>({
    ...handlers,
    // 続けて変えたとき、頼んだ順に終わらせる。
    scope: { id: "settings" },
  });
  // 選び終わるのを待つ間も、ほかの設定を変えられるようにする。
  const pick = useMutation<Settings, Refusal, SettingsRequest>(handlers);
  if (!settings) return null;

  const send = (request: SettingsRequest) => {
    setRefused(null);
    (request.type === "pick-folder" ? pick : change).mutate(request);
  };
  const note = (...types: Type[]) =>
    refused && types.includes(refused.type) ? (
      <p className="note" role="alert">
        {refusalText(refused.refusal, settings)}
      </p>
    ) : null;
  // 返事を待つ間に押し直しても、逆にならないようにする。
  const login = change.isPending && change.variables.type === "set-login" && change.variables;
  const setFolder = (folder: FolderChoice) => {
    if (folder === "pick") send({ type: "pick-folder" });
    else if (folder !== "other") send({ type: "set-folder", folder });
  };
  const picked: Choice<FolderChoice>[] =
    settings.folder === "other" ? [{ value: "other", text: settings.folderName }] : [];

  return (
    <main className="form" ref={fitWindow}>
      <label htmlFor="format">形式</label>
      <Popup
        id="format"
        value={settings.format}
        choices={FORMATS}
        onChange={(format) => send({ type: "set-format", format })}
      />
      {note("set-format")}

      <label htmlFor="rate">フレームレート</label>
      <Popup
        id="rate"
        value={String(settings.rate)}
        choices={settings.rates.map((rate) => ({ value: String(rate), text: `${rate} fps` }))}
        onChange={(rate) => send({ type: "set-rate", rate: Number(rate) })}
      />
      {note("set-rate")}

      <label htmlFor="folder">保存先</label>
      <Popup
        id="folder"
        value={settings.folder}
        choices={[...FOLDERS, ...picked, PICK]}
        onChange={setFolder}
      />
      {note("set-folder", "pick-folder")}

      <span id="shortcut-label">ショートカット</span>
      <ShortcutField
        shortcut={settings.shortcut}
        refused={refused?.type === "set-shortcut" ? refused.refusal.tried : undefined}
        onWait={(waits) => send({ type: "wait-for-keys", waits })}
        onKeys={(shortcut: Shortcut) => send({ type: "set-shortcut", shortcut })}
      />
      {note("set-shortcut") ??
        (!settings.hasShortcut && !change.isPending && (
          <p className="note">macOS に登録できず、効いていません</p>
        ))}

      <label className="check">
        <input
          type="checkbox"
          checked={login ? login.opens : settings.opensAtLogin}
          onChange={(event) => send({ type: "set-login", opens: event.target.checked })}
        />
        ログイン時に開く
      </label>
      {note("set-login")}
    </main>
  );
}
