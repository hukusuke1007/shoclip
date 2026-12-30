import { LANGUAGES } from "@app/languages";
import { useCopy } from "../copy";
import { homeOf, type Locale } from "../locales";
import { chooseLook, useIsDark } from "../look";
import { REPOSITORY } from "../site";
import { Name } from "./Name";

const SUN =
  "M8 5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM8 1v1.4M8 13.6V15M1 8h1.4M13.6 8H15M3 3l1 1M12 12l1 1M3 13l1-1M12 4l1-1";
const MOON = "M13.6 9.6A6 6 0 0 1 6.4 2.4a6 6 0 1 0 7.2 7.2z";

/** GitHub の印（Octicons の mark-github） */
const GITHUB =
  "M6.766 11.328c-2.063-.25-3.516-1.734-3.516-3.656 0-.781.281-1.625.75-2.188-.203-.515-.172-1.609.063-2.062.625-.078 1.468.25 1.968.703.594-.187 1.219-.281 1.985-.281.765 0 1.39.094 1.953.265.484-.437 1.344-.765 1.969-.687.218.422.25 1.515.046 2.047.5.593.766 1.39.766 2.203 0 1.922-1.453 3.375-3.547 3.64.531.344.89 1.094.89 1.954v1.625c0 .468.391.734.86.547C13.781 14.359 16 11.53 16 8.03 16 3.61 12.406 0 7.984 0 3.563 0 0 3.61 0 8.031a7.88 7.88 0 0 0 5.172 7.422c.422.156.828-.125.828-.547v-1.25c-.219.094-.5.156-.75.156-1.031 0-1.64-.562-2.078-1.609-.172-.422-.36-.672-.719-.719-.187-.015-.25-.093-.25-.187 0-.188.313-.328.625-.328.453 0 .844.281 1.25.86.313.452.64.655 1.031.655s.641-.14 1-.5c.266-.265.47-.5.657-.656";

/** トップページのヘッダー。言語と明るさを変えられる。 */
export function Header({ locale }: { locale: Locale }) {
  const copy = useCopy();
  const isDark = useIsDark();
  const label = isDark ? copy.toLight : copy.toDark;
  return (
    <header>
      <Name />
      <div className="tools">
        <a href={REPOSITORY} aria-label="GitHub">
          <svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
            <path d={GITHUB} />
          </svg>
          <span>GitHub</span>
        </a>
        <select
          aria-label={copy.language}
          value={homeOf(locale)}
          onChange={({ target }) => location.assign(target.value)}
        >
          {LANGUAGES.map(({ value, text }) => (
            <option key={value} value={homeOf(value)}>
              {text}
            </option>
          ))}
        </select>
        <button
          type="button"
          aria-label={label}
          title={label}
          onClick={() => chooseLook(isDark ? "light" : "dark")}
        >
          <svg
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth={1.4}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d={isDark ? SUN : MOON} />
          </svg>
        </button>
      </div>
    </header>
  );
}
