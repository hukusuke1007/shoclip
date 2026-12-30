import type { ReactNode } from "react";
import type { Appearance } from "../api";
import { useTexts } from "../texts";

type Choice = Appearance | "auto";

const CHOICES = ["auto", "light", "dark"] as const;

/** 設定の窓の縮図。色は、置いた所の `light` か `dark` で決まる。 */
function Miniature() {
  return (
    <svg viewBox="0 0 112 70" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <path className="back" d="M0 0h112v70H0z" />
      <path className="panel" d="M16 20a6 6 0 0 1 6-6h90v56H16z" />
      <path className="side" d="M16 20a6 6 0 0 1 6-6h24v56H16z" />
      <path
        className="chosen"
        d="M20 33a2 2 0 0 1 2-2h18a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H22a2 2 0 0 1-2-2z"
      />
      <path className="text" d="M23 21h.01M28 21h.01M33 21h.01" />
      <path className="text" d="M24 34.5h10M24 44h12M24 52h8M62 24h14M62 38h18M62 50h12M62 62h16" />
      <path className="line" d="M46 30h66M62 44h50M62 56h50" />
      <path className="on" d="M99 38h5" />
      <path className="off" d="M99 50h5M99 62h5" />
    </svg>
  );
}

interface Props {
  /** `null` なら macOS に合わせる */
  appearance: Appearance | null;
  onChange: (appearance: Appearance | null) => void;
  note: ReactNode;
}

/** 明るい画面と暗い画面の、どちらにするか。 */
export function Design({ appearance, onChange, note }: Props) {
  const { design } = useTexts();
  const now: Choice = appearance ?? "auto";
  return (
    <section aria-labelledby="design-title">
      <h2 id="design-title">{design.title}</h2>
      <fieldset className="looks" aria-labelledby="design-title">
        {CHOICES.map((one) => (
          <label key={one}>
            <input
              type="radio"
              name="appearance"
              checked={one === now}
              onChange={() => onChange(one === "auto" ? null : one)}
            />
            <span className="look">
              {one !== "dark" && (
                <span className="light">
                  <Miniature />
                </span>
              )}
              {one !== "light" && (
                <span className="dark">
                  <Miniature />
                </span>
              )}
            </span>
            {design[one]}
          </label>
        ))}
      </fieldset>
      {note}
    </section>
  );
}
