import { useCopy } from "../copy";
import { type Locale, policyOf } from "../locales";
import { LICENSE, REPOSITORY } from "../site";
import { Name } from "./Name";

export function Footer({ locale }: { locale: Locale }) {
  const copy = useCopy();
  return (
    <footer>
      <Name />
      <nav>
        <a href={REPOSITORY}>GitHub</a>
        <a href={policyOf(locale)}>{copy.privacy}</a>
        <a href={LICENSE}>{copy.license}</a>
      </nav>
    </footer>
  );
}
