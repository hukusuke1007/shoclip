import { useTexts } from "../texts";

const PANES = ["capture", "agents", "general", "about"] as const;
export type Pane = (typeof PANES)[number];

/** URL の `#` の後から決める。 */
export const paneOf = (hash: string): Pane =>
  PANES.find((pane) => hash === `#${pane}`) ?? "capture";

/** 16×16 の線画 */
const ICONS: Record<Pane, string> = {
  capture:
    "M2 5.5v-2A1.5 1.5 0 0 1 3.5 2h2M10.5 2h2A1.5 1.5 0 0 1 14 3.5v2M14 10.5v2a1.5 1.5 0 0 1-1.5 1.5h-2M5.5 14h-2A1.5 1.5 0 0 1 2 12.5v-2",
  agents:
    "M5 5h6a2.5 2.5 0 0 1 2.5 2.5V11a2.5 2.5 0 0 1-2.5 2.5H5A2.5 2.5 0 0 1 2.5 11V7.5A2.5 2.5 0 0 1 5 5M8 5V2.2M6 8.4V10M10 8.4V10M.9 8.4v1.8M15.1 8.4v1.8",
  general:
    "M2 5h6.2M11.8 5H14M2 11h2.2M7.8 11H14M8.2 5a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 1 0-3.6 0M4.2 11a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 1 0-3.6 0",
  about: "M2 8a6 6 0 1 0 12 0A6 6 0 1 0 2 8M8 7.5V11M8 5v.01",
};

/** 分類の名前 */
export const usePaneNames = (): Record<Pane, string> => {
  const { settings, agents } = useTexts();
  return { ...settings, agents: agents.title };
};

interface Props {
  pane: Pane;
  onPane: (pane: Pane) => void;
}

/** 左の一覧。空いている所をつかむと、窓が動く。 */
export function Panes({ pane, onPane }: Props) {
  const names = usePaneNames();
  return (
    <fieldset className="panes" data-carry>
      {PANES.map((one) => (
        <label key={one}>
          <input type="radio" name="pane" checked={pane === one} onChange={() => onPane(one)} />
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d={ICONS[one]} />
          </svg>
          {names[one]}
        </label>
      ))}
    </fieldset>
  );
}
