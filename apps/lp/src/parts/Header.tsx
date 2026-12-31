import { LANGUAGES } from "@app/languages";
import { useCopy } from "../copy";
import { homeOf, type Locale } from "../locales";
import { chooseLook, useIsDark } from "../look";
import { REPOSITORY } from "../site";
import { GitHub } from "./icons";
import { Name } from "./Name";

const SUN =
  "M8 5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM8 1v1.4M8 13.6V15M1 8h1.4M13.6 8H15M3 3l1 1M12 12l1 1M3 13l1-1M12 4l1-1";
const MOON = "M13.6 9.6A6 6 0 0 1 6.4 2.4a6 6 0 1 0 7.2 7.2z";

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
          <GitHub />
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
