import { useMutation, useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { type AttachPlace, askAppIcons, openAttachPermission, type Settings } from "../api";
import { useTexts } from "../texts";
import { Switch } from "./Switch";

const PLACES: { place: AttachPlace; name: string }[] = [
  { place: "t3-code", name: "T3 Code" },
  { place: "cmux", name: "cmux" },
  { place: "ghostty", name: "Ghostty" },
  { place: "grok-build", name: "Grok Build" },
  { place: "vs-code", name: "VS Code" },
  { place: "slack", name: "Slack" },
];

interface Props {
  settings: Pick<Settings, "attaches" | "attachTo" | "lacksAttach" | "addsByHand">;
  onChange: (attaches: boolean) => void;
  onPlace: (place: AttachPlace, attaches: boolean) => void;
  note: ReactNode;
}

/** 撮ったものを、使っているアプリの入力欄に添付するための設定。 */
export function Attach({ settings, onChange, onPlace, note }: Props) {
  const { attach, permission } = useTexts();
  const { mutate } = useMutation({ mutationFn: openAttachPermission });
  const { attaches, attachTo, lacksAttach, addsByHand } = settings;
  // どれも許されていないときは、上の1行で足りる。
  const isPartly = lacksAttach.length < attachTo.length;
  const { data: icons } = useQuery({
    queryKey: ["app-icons"],
    queryFn: askAppIcons,
    enabled: attaches,
  });
  return (
    <section aria-labelledby="attach-title">
      <h2 id="attach-title">{attach.title}</h2>
      <Switch isOn={attaches} onChange={onChange}>
        {attach.allow}
      </Switch>
      {lacksAttach.length > 0 && (
        <div className="row">
          <p className="note" role="alert">
            {addsByHand ? attach.add : attach.needs}
          </p>
          <button type="button" onClick={() => mutate()}>
            {permission.open}
          </button>
        </div>
      )}
      {attaches &&
        PLACES.map(({ place, name }) => {
          const icon = icons?.find((one) => one.place === place);
          return (
            <Switch
              key={place}
              isOn={attachTo.includes(place)}
              onChange={(isOn) => onPlace(place, isOn)}
            >
              {icon ? <img src={icon.url} alt="" /> : <i />}
              {name}
              {isPartly && lacksAttach.includes(place) && (
                <small className="note">{attach.lacks}</small>
              )}
            </Switch>
          );
        })}
      {note}
    </section>
  );
}
