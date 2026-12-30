import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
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
  const change = useMutation<Settings, Refusal, SettingsRequest>({
    mutationFn: askSettings,
    // 続けて変えたとき、頼んだ順に終わらせる。
    scope: { id: "settings" },
    onSuccess: (next) => client.setQueryData(["settings"], next),
  });
  if (!settings) return null;

  const failed = change.error ? change.variables?.type : undefined;
  const note = (...types: SettingsRequest["type"][]) =>
    change.error && failed && types.includes(failed) ? (
      <p className="note" role="alert">
        {refusalText(change.error, settings.shortcut)}
      </p>
    ) : null;
  const setFolder = (folder: FolderChoice) => {
    if (folder === "pick") change.mutate({ type: "pick-folder" });
    else if (folder !== "other") change.mutate({ type: "set-folder", folder });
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
        onChange={(format) => change.mutate({ type: "set-format", format })}
      />
      {note("set-format")}

      <label htmlFor="rate">フレームレート</label>
      <Popup
        id="rate"
        value={String(settings.rate)}
        choices={settings.rates.map((rate) => ({ value: String(rate), text: `${rate} fps` }))}
        onChange={(rate) => change.mutate({ type: "set-rate", rate: Number(rate) })}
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
        refused={failed === "set-shortcut" ? change.error?.tried : undefined}
        onWait={(waits) => change.mutate({ type: "wait-for-keys", waits })}
        onKeys={(shortcut: Shortcut) => change.mutate({ type: "set-shortcut", shortcut })}
      />
      {note("set-shortcut") ??
        (!settings.hasShortcut && failed === undefined && !change.isPending && (
          <p className="note">{"ほかのアプリが使っているキーです。\n今は効いていません"}</p>
        ))}

      <label className="check">
        <input
          type="checkbox"
          checked={settings.opensAtLogin}
          onChange={(event) => change.mutate({ type: "set-login", opens: event.target.checked })}
        />
        ログイン時に開く
      </label>
      {note("set-login")}
    </main>
  );
}
