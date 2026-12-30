import { useQuery } from "@tanstack/react-query";
import { type SyntheticEvent, useState } from "react";
import icon from "../../app-icon.svg?no-inline";
import { type Link, openLink, showTutorial } from "../api";
import { useTexts } from "../texts";
import { LinkIcon } from "./LinkIcon";

const ACCOUNT = "@hobbydevelop";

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

export function About({ version }: { version: string }) {
  const { about, tutorial, update } = useTexts();
  return (
    <section className="about">
      <button
        type="button"
        className="site"
        aria-label={about.site}
        title={about.site}
        onClick={open("site")}
      >
        <img className="app-icon" src={`${icon}#svgView(viewBox(100,100,824,824))`} alt="" />
      </button>
      <h2>ShoClip</h2>
      <p>{update.version.replace("{version}", version)}</p>
      <button type="button" className="guide" onClick={() => void showTutorial()}>
        {tutorial.title}
      </button>
      <div className="links">
        <button type="button" onClick={open("github")}>
          <LinkIcon link="github" />
          GitHub
        </button>
        <button type="button" aria-label={`${about.x} ${ACCOUNT}`} onClick={open("x")}>
          <LinkIcon link="x" />
          {ACCOUNT}
        </button>
        <button type="button" aria-label={`${about.license} MIT`} onClick={open("license")}>
          <LinkIcon link="license" />
          MIT License
        </button>
      </div>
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
