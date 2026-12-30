import { useMutation } from "@tanstack/react-query";
import { type AttachPlace, openAttachPermission, type Settings } from "../api";
import { useTexts } from "../texts";

const PLACES: { place: AttachPlace; name: string }[] = [
  { place: "t3-code", name: "T3 Code" },
  { place: "cmux", name: "cmux" },
  { place: "ghostty", name: "Ghostty" },
  { place: "grok-build", name: "Grok Build" },
  { place: "vs-code", name: "VS Code" },
  { place: "slack", name: "Slack" },
];

interface Props {
  settings: Pick<Settings, "attaches" | "attachTo" | "canAttach">;
  onChange: (attaches: boolean) => void;
  onPlace: (place: AttachPlace, attaches: boolean) => void;
}

/** 撮ったものを、使っているアプリの入力欄に添付するための設定。 */
export function Attach({ settings, onChange, onPlace }: Props) {
  const { attach, permission } = useTexts();
  const { mutate } = useMutation({ mutationFn: openAttachPermission });
  const { attaches, attachTo, canAttach } = settings;
  const hasTerminal = attachTo.includes("cmux") || attachTo.includes("ghostty");
  return (
    <section aria-labelledby="attach-title">
      <h2 id="attach-title">{attach.title}</h2>
      <label className="check">
        <input
          type="checkbox"
          checked={attaches}
          onChange={(event) => onChange(event.target.checked)}
        />
        {attach.allow}
      </label>
      {attaches && !canAttach && (
        <>
          <p className="note" role="alert">
            {attach.needs}
          </p>
          <button type="button" className="aside" onClick={() => mutate()}>
            {permission.open}
          </button>
        </>
      )}
      {attaches && (
        <>
          <div className="places">
            {PLACES.map(({ place, name }) => (
              <label key={place} className="check">
                <input
                  type="checkbox"
                  checked={attachTo.includes(place)}
                  onChange={(event) => onPlace(place, event.target.checked)}
                />
                {name}
              </label>
            ))}
          </div>
          {hasTerminal && <p className="hint">{attach.terminal}</p>}
          {attachTo.includes("slack") && <p className="hint">{attach.slack}</p>}
        </>
      )}
    </section>
  );
}
