import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import {
  askSettings,
  type Folder,
  fitWindow,
  type Kind,
  openKeyboard,
  type Purpose,
  type Refusal,
  type Settings,
  type SettingsRequest,
  type Shortcut,
} from "../api";
import { useCarry } from "../effects/useCarry";
import { FOLDER } from "../marks";
import { LANGUAGES, type Language } from "../languages";
import { IS_LINUX } from "../os";
import { useTexts } from "../texts";
import { About } from "./About";
import { Agents } from "./Agents";
import { Design } from "./Design";
import { Group } from "./Group";
import { type Pane, Panes, usePaneNames } from "./Panes";
import { type Choice, Popup } from "./Popup";
import { ShortcutField } from "./ShortcutField";
import { Switch } from "./Switch";
import { type Keys, refusalText } from "./text";
import { Updates } from "./Updates";

type Type = SettingsRequest["type"];
type FolderChoice = Folder | "pick";

const FORMATS: Choice<Settings["format"]>[] = [
  { value: "mp4", text: "MP4" },
  { value: "gif", text: "GIF" },
];
const IMAGE_FORMATS: Choice<Settings["imageFormat"]>[] = [
  { value: "png", text: "PNG" },
  { value: "jpeg", text: "JPEG" },
];

interface Props {
  settings: Settings;
  pane: Pane;
  onPane: (pane: Pane) => void;
}

export function SettingsForm({ settings, pane, onPane }: Props) {
  const texts = useTexts();
  const names = usePaneNames();
  useCarry();
  const client = useQueryClient();
  // 続けて変えると、`useMutation` は最後の頼みの結果しか持たない。先の頼みが断られたことも見せる。
  const [refused, setRefused] = useState<{ request: SettingsRequest; refusal: Refusal } | null>(
    null,
  );
  /** 新しいキーを待っているもの */
  const [waiting, setWaiting] = useState<Purpose | null>(null);
  const { mutate: showKeyboard } = useMutation({ mutationFn: openKeyboard });
  const handlers = {
    mutationFn: askSettings,
    onSuccess: (next: Settings) => client.setQueryData(["settings"], next),
    onError: (refusal: Refusal, request: SettingsRequest) => setRefused({ request, refusal }),
  };
  const change = useMutation<Settings, Refusal, SettingsRequest>({
    ...handlers,
    // 続けて変えたとき、頼んだ順に終わらせる。
    scope: { id: "settings" },
  });
  // 選び終わるのを待つ間も、ほかの設定を変えられるようにする。
  const pick = useMutation<Settings, Refusal, SettingsRequest>(handlers);

  const send = (request: SettingsRequest) => {
    setRefused(null);
    (request.type === "pick-folder" ? pick : change).mutate(request);
  };
  const allKeys: Record<Purpose, Keys> = {
    video: { shortcut: settings.shortcut, works: settings.hasShortcut },
    image: { shortcut: settings.imageShortcut, works: settings.hasImageShortcut },
    trash: { shortcut: settings.trashShortcut, works: settings.hasTrashShortcut },
  };
  const note = (...types: Type[]) =>
    refused && types.includes(refused.request.type) ? (
      <p className="note" role="alert">
        {refusalText(refused.refusal, allKeys.video, texts)}
      </p>
    ) : null;
  const shortcut = (kind: Purpose, name = texts.settings.shortcut) => {
    const keys = allKeys[kind];
    // Linux では、デスクトップの設定で決める。
    if (IS_LINUX) {
      return (
        <div className="row">
          <span id={`${kind}-label`}>{name}</span>
          <button
            type="button"
            id={kind}
            aria-labelledby={`${kind}-label ${kind}`}
            onClick={() => showKeyboard()}
          >
            {keys.works ? keys.shortcut : texts.settings.pressKeys}
          </button>
        </div>
      );
    }
    const request = refused?.request;
    const isRefused =
      (request?.type === "set-shortcut" || request?.type === "reset-shortcut") &&
      request.kind === kind;
    const refusal = isRefused ? refused?.refusal : undefined;
    return (
      <>
        <div className="row">
          <span id={`${kind}-label`}>{name}</span>
          <ShortcutField
            id={kind}
            shortcut={keys.shortcut}
            refused={refusal?.tried}
            onReset={
              settings.changedShortcuts.includes(kind)
                ? () => send({ type: "reset-shortcut", kind })
                : undefined
            }
            onWait={(waits) => {
              setWaiting(waits ? kind : null);
              send({ type: "wait-for-keys", waits });
            }}
            onKeys={(pressed: Shortcut) => {
              setWaiting(null);
              send({ type: "set-shortcut", kind, shortcut: pressed });
            }}
          />
        </div>
        {waiting === kind && settings.systemUsesKeys && (
          <div className="row">
            <p className="note">{texts.settings.systemKeys}</p>
            {/* 押し始めでフォーカスを移さない。移すと、押し終わる前にこの行が消える。 */}
            <button
              type="button"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => showKeyboard()}
            >
              {texts.permission.open}
            </button>
          </div>
        )}
        {refusal ? (
          <p className="note" role="alert">
            {refusalText(refusal, keys, texts)}
          </p>
        ) : (
          !keys.works && !change.isPending && <p className="note">{texts.settings.notRegistered}</p>
        )}
      </>
    );
  };
  // 返事を待つ間に押し直しても、逆にならないようにする。
  const login = change.isPending && change.variables.type === "set-login" && change.variables;
  const folder = (kind: Kind) => {
    const isVideo = kind === "video";
    const now = isVideo ? settings.folder : settings.imageFolder;
    const name = isVideo ? settings.folderName : settings.imageFolderName;
    const picked: Choice<FolderChoice>[] =
      now === "other" ? [{ value: "other", text: name, isPath: true }] : [];
    const request = refused?.request;
    const isRefused =
      (request?.type === "set-folder" || request?.type === "pick-folder") && request.kind === kind;
    return (
      <>
        <div className="row">
          <label htmlFor={`${kind}-folder`}>{texts.settings.folder}</label>
          <div className="place">
            {/* 続けて押したときに、選ぶ画面を2つ出さない。 */}
            <button
              type="button"
              className="mark"
              aria-label={texts.settings.pickFolder}
              title={texts.settings.pickFolder}
              disabled={pick.isPending}
              onClick={() => send({ type: "pick-folder", kind })}
            >
              <svg viewBox="0 0 16 16" aria-hidden="true">
                <path d={FOLDER} />
              </svg>
            </button>
            <Popup
              id={`${kind}-folder`}
              value={now}
              choices={[
                { value: "desktop", text: texts.folders.desktop },
                { value: "movies", text: texts.folders.movies },
                { value: "downloads", text: texts.folders.downloads },
                ...picked,
                { value: "pick", text: texts.settings.other, isApart: true },
              ]}
              onChange={(chosen) => {
                if (chosen === "pick") send({ type: "pick-folder", kind });
                else if (chosen !== "other") send({ type: "set-folder", kind, folder: chosen });
              }}
            />
          </div>
        </div>
        {isRefused && note("set-folder", "pick-folder")}
      </>
    );
  };
  const sound = (kind: Kind, name: string) => {
    const request = refused?.request;
    return (
      <>
        <Switch
          isOn={kind === "video" ? settings.playsVideoSound : settings.playsSound}
          onChange={(plays) => send({ type: "set-sound", kind, plays })}
        >
          {name}
        </Switch>
        {request?.type === "set-sound" && request.kind === kind && note("set-sound")}
      </>
    );
  };
  const [first, ...others] = LANGUAGES;
  const languages: Choice<Language | "auto">[] = [
    { value: "auto", text: texts.settings.automatic },
    { ...first, isApart: true },
    ...others,
  ];

  return (
    <main className="form" ref={fitWindow}>
      <Panes pane={pane} onPane={onPane} />
      <h1 className="header" data-carry>
        {names[pane]}
      </h1>
      <div className="body" data-carry>
        {pane === "capture" && (
          <>
            <Group title={texts.settings.image}>
              {shortcut("image")}
              <div className="row">
                <label htmlFor="image-format">{texts.settings.format}</label>
                <Popup
                  id="image-format"
                  value={settings.imageFormat}
                  choices={IMAGE_FORMATS}
                  onChange={(format) => send({ type: "set-image-format", format })}
                />
              </div>
              {note("set-image-format")}
              {folder("image")}
              {sound("image", texts.settings.sound)}
            </Group>

            <Group title={texts.settings.video}>
              {shortcut("video")}
              {!IS_LINUX && (
                <div className="row">
                  <label htmlFor="format">{texts.settings.format}</label>
                  <Popup
                    id="format"
                    value={settings.format}
                    choices={FORMATS}
                    onChange={(format) => send({ type: "set-format", format })}
                  />
                </div>
              )}
              {note("set-format")}
              <div className="row">
                <label htmlFor="rate">{texts.settings.rate}</label>
                <Popup
                  id="rate"
                  value={String(settings.rate)}
                  choices={settings.rates.map((rate) => ({
                    value: String(rate),
                    text: `${rate} fps`,
                  }))}
                  onChange={(rate) => send({ type: "set-rate", rate: Number(rate) })}
                />
              </div>
              {note("set-rate")}
              <div className="row">
                <label htmlFor="length">{texts.settings.length}</label>
                <Popup
                  id="length"
                  value={String(settings.minutes)}
                  choices={settings.lengths.map((minutes) => ({
                    value: String(minutes),
                    text: minutes
                      ? texts.settings.minutes.replace("{minutes}", String(minutes))
                      : texts.settings.unlimited,
                    isApart: !minutes,
                  }))}
                  onChange={(chosen) =>
                    send({
                      type: "set-minutes",
                      minutes: chosen === "null" ? null : Number(chosen),
                    })
                  }
                />
              </div>
              {note("set-minutes")}
              {folder("video")}
              {sound("video", texts.settings.recordSound)}
            </Group>

            <Group title={texts.settings.preview}>
              <div className="row">
                <label htmlFor="closing">{texts.settings.closing}</label>
                <Popup
                  id="closing"
                  value={String(settings.closesAfter)}
                  choices={settings.closings.map((seconds) => ({
                    value: String(seconds),
                    text: seconds
                      ? texts.settings.closesAfter.replace("{seconds}", String(seconds))
                      : texts.settings.never,
                    isApart: !seconds,
                  }))}
                  onChange={(chosen) =>
                    send({
                      type: "set-closing",
                      seconds: chosen === "null" ? null : Number(chosen),
                    })
                  }
                />
              </div>
              {note("set-closing")}
              {/* Linux では、知らせを出している間だけ効くキーを作れない。 */}
              {!IS_LINUX && shortcut("trash", texts.notice.trash)}
            </Group>
          </>
        )}
        {pane === "agents" && (
          <Agents
            allows={settings.allowsAgents}
            commands={settings.commands}
            onChange={(allows) => send({ type: "set-agents", allows })}
            note={note("set-agents")}
          />
        )}
        {pane === "general" && (
          <>
            <Design
              appearance={settings.appearance}
              onChange={(appearance) => send({ type: "set-appearance", appearance })}
              note={note("set-appearance")}
            />
            <Group title={texts.settings.basics}>
              <div className="row">
                <label htmlFor="language">{texts.settings.language}</label>
                <Popup
                  id="language"
                  value={settings.language ?? "auto"}
                  choices={languages}
                  onChange={(chosen) =>
                    send({ type: "set-language", language: chosen === "auto" ? null : chosen })
                  }
                />
              </div>
              {note("set-language")}
              <Switch
                isOn={login ? login.opens : settings.opensAtLogin}
                onChange={(opens) => send({ type: "set-login", opens })}
              >
                {texts.settings.login}
              </Switch>
              {note("set-login")}
            </Group>
            <Updates
              version={settings.version}
              checks={settings.checksUpdates}
              onChange={(checks) => send({ type: "set-check-updates", checks })}
              note={note("set-check-updates")}
            />
          </>
        )}
        {pane === "about" && <About version={settings.version} />}
      </div>
    </main>
  );
}
