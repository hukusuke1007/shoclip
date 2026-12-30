import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import {
  askSettings,
  type Folder,
  fitWindow,
  type Kind,
  type Refusal,
  type Settings,
  type SettingsRequest,
  type Shortcut,
} from "../api";
import { LANGUAGES, type Language, useTexts } from "../texts";
import { About } from "./About";
import { Agents } from "./Agents";
import { Attach } from "./Attach";
import { type Choice, Popup } from "./Popup";
import { ShortcutField } from "./ShortcutField";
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

const PANES = ["capture", "general", "about"] as const;
export type Pane = (typeof PANES)[number];

/** URL の `#` の後から決める。 */
export const paneOf = (hash: string): Pane =>
  PANES.find((pane) => hash === `#${pane}`) ?? "capture";

interface Props {
  settings: Settings;
  pane: Pane;
  onPane: (pane: Pane) => void;
}

export function SettingsForm({ settings, pane, onPane }: Props) {
  const texts = useTexts();
  const client = useQueryClient();
  // 続けて変えると、`useMutation` は最後の頼みの結果しか持たない。先の頼みが断られたことも見せる。
  const [refused, setRefused] = useState<{ request: SettingsRequest; refusal: Refusal } | null>(
    null,
  );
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
  const keysOf = (kind: Kind): Keys =>
    kind === "video"
      ? { shortcut: settings.shortcut, works: settings.hasShortcut }
      : { shortcut: settings.imageShortcut, works: settings.hasImageShortcut };
  const note = (...types: Type[]) =>
    refused && types.includes(refused.request.type) ? (
      <p className="note" role="alert">
        {refusalText(refused.refusal, keysOf("video"), texts)}
      </p>
    ) : null;
  const shortcut = (kind: Kind) => {
    const keys = keysOf(kind);
    const request = refused?.request;
    const refusal =
      request?.type === "set-shortcut" && request.kind === kind ? refused?.refusal : undefined;
    return (
      <>
        <span id={`${kind}-label`} className="name">
          {texts.settings.shortcut}
        </span>
        <ShortcutField
          id={kind}
          shortcut={keys.shortcut}
          refused={refusal?.tried}
          onWait={(waits) => send({ type: "wait-for-keys", waits })}
          onKeys={(pressed: Shortcut) => send({ type: "set-shortcut", kind, shortcut: pressed })}
        />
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
    const picked: Choice<FolderChoice>[] = now === "other" ? [{ value: "other", text: name }] : [];
    const request = refused?.request;
    const isRefused =
      (request?.type === "set-folder" || request?.type === "pick-folder") && request.kind === kind;
    return (
      <>
        <label htmlFor={`${kind}-folder`}>{texts.settings.folder}</label>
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
        {isRefused && note("set-folder", "pick-folder")}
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
      <fieldset className="panes">
        {PANES.map((one) => (
          <label key={one}>
            <input type="radio" name="pane" checked={pane === one} onChange={() => onPane(one)} />
            {texts.settings[one]}
          </label>
        ))}
      </fieldset>
      {pane === "capture" && (
        <>
          <section aria-labelledby="image-title">
            <h2 id="image-title">{texts.settings.image}</h2>
            {shortcut("image")}
            <label htmlFor="image-format">{texts.settings.format}</label>
            <Popup
              id="image-format"
              value={settings.imageFormat}
              choices={IMAGE_FORMATS}
              onChange={(format) => send({ type: "set-image-format", format })}
            />
            {note("set-image-format")}
            {folder("image")}
          </section>

          <section aria-labelledby="video-title">
            <h2 id="video-title">{texts.settings.video}</h2>
            {shortcut("video")}
            <label htmlFor="format">{texts.settings.format}</label>
            <Popup
              id="format"
              value={settings.format}
              choices={FORMATS}
              onChange={(format) => send({ type: "set-format", format })}
            />
            {note("set-format")}
            <label htmlFor="rate">{texts.settings.rate}</label>
            <Popup
              id="rate"
              value={String(settings.rate)}
              choices={settings.rates.map((rate) => ({ value: String(rate), text: `${rate} fps` }))}
              onChange={(rate) => send({ type: "set-rate", rate: Number(rate) })}
            />
            {note("set-rate")}
            {folder("video")}
          </section>
        </>
      )}
      {pane === "general" && (
        <>
          <section>
            <label htmlFor="language">{texts.settings.language}</label>
            <Popup
              id="language"
              value={settings.language ?? "auto"}
              choices={languages}
              onChange={(chosen) =>
                send({ type: "set-language", language: chosen === "auto" ? null : chosen })
              }
            />
            {note("set-language")}

            <label className="check">
              <input
                type="checkbox"
                checked={login ? login.opens : settings.opensAtLogin}
                onChange={(event) => send({ type: "set-login", opens: event.target.checked })}
              />
              {texts.settings.login}
            </label>
            {note("set-login")}
          </section>
          <Attach
            settings={settings}
            onChange={(attaches) => send({ type: "set-attach", attaches })}
            onPlace={(place, attaches) => send({ type: "set-attach-to", place, attaches })}
          />
          {note("set-attach", "set-attach-to")}
          <Agents
            allows={settings.allowsAgents}
            onChange={(allows) => send({ type: "set-agents", allows })}
          />
          {note("set-agents")}
          <Updates
            version={settings.version}
            checks={settings.checksUpdates}
            onChange={(checks) => send({ type: "set-check-updates", checks })}
          />
          {note("set-check-updates")}
        </>
      )}
      {pane === "about" && <About version={settings.version} />}
    </main>
  );
}
