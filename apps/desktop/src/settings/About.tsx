import { useQuery } from "@tanstack/react-query";
import { type SyntheticEvent, useState } from "react";
import { type Link, openLink } from "../api";
import { useTexts } from "../texts";

const ACCOUNT = "@hobbydevelop";
const REPOSITORY = "hukusuke1007/shoclip";

interface Library {
  name: string;
  version: string;
  license: string;
  url: string | null;
  /** `texts` の何番目か */
  texts: number[];
}

/** `pnpm --filter desktop libraries` で作る。大きいので、開いたときに初めて読む */
interface Licenses {
  libraries: Library[];
  texts: string[];
}

const read = async (): Promise<Licenses> => {
  const { default: json } = await import("./licenses.json?raw");
  return JSON.parse(json);
};

const open = (link: Link) => () => void openLink(link);

export function About() {
  const { about, settings } = useTexts();
  return (
    <section className="about" aria-labelledby="about-title">
      <h2 id="about-title">{settings.about}</h2>
      <span className="name">{about.x}</span>
      <button type="button" aria-label={`${about.x} ${ACCOUNT}`} onClick={open("x")}>
        {ACCOUNT}
      </button>
      <span className="name">GitHub</span>
      <button type="button" aria-label={`GitHub ${REPOSITORY}`} onClick={open("github")}>
        {REPOSITORY}
      </button>
      <span className="name">{about.license}</span>
      <button type="button" aria-label={`${about.license} MIT`} onClick={open("license")}>
        MIT License
      </button>
      <Libraries />
    </section>
  );
}

function Libraries() {
  const { about } = useTexts();
  const [isOpen, setIsOpen] = useState(false);
  const { data } = useQuery({ queryKey: ["licenses"], queryFn: read, enabled: isOpen });
  return (
    <details onToggle={(event) => setIsOpen(event.currentTarget.open)}>
      <summary>{about.libraries}</summary>
      {isOpen && (
        <ul aria-label={about.libraries}>
          {data?.libraries.map((library) => (
            <LibraryRow
              key={`${library.name} ${library.version}`}
              library={library}
              texts={data.texts}
            />
          ))}
        </ul>
      )}
    </details>
  );
}

function LibraryRow({ library, texts }: { library: Library; texts: string[] }) {
  const [isOpen, setIsOpen] = useState(false);
  const toggle = (event: SyntheticEvent<HTMLDetailsElement>) => {
    // 外側の一覧まで、開いたと取り違えない。
    event.stopPropagation();
    setIsOpen(event.currentTarget.open);
  };
  return (
    <li>
      <details onToggle={toggle}>
        <summary>
          {library.name} {library.version}
          <span>{library.license}</span>
        </summary>
        {isOpen && (
          <pre>{[library.url, ...library.texts.map((index) => texts[index])].join("\n\n")}</pre>
        )}
      </details>
    </li>
  );
}
