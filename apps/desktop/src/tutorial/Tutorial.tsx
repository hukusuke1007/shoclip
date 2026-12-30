import { useMutation } from "@tanstack/react-query";
import { type ReactNode, useState } from "react";
import { closeTutorial, fitWindow, type Settings } from "../api";
import { useCarry } from "../effects/useCarry";
import { useClock } from "../effects/useClock";
import { useEventListener } from "../effects/useEventListener";
import { useTexts } from "../texts";
import { Register } from "./Register";
import { ASK, Ask } from "./stage/Ask";
import { type Film, keysOf } from "./stage/motion";
import { HEIGHT, WIDTH } from "./stage/parts";
import { SAVE, Save } from "./stage/Save";
import { SHOOT, Shoot } from "./stage/Shoot";

const PAGES = ["shoot", "agents", "save"] as const;
type PageName = (typeof PAGES)[number];
const FILMS: Record<PageName, Film> = { shoot: SHOOT, agents: ASK, save: SAVE };

/** 初めて起動したときに出す、使い方の3枚。 */
export function Tutorial({ settings }: { settings: Settings }) {
  const { tutorial } = useTexts();
  const [at, setAt] = useState(0);
  const { mutate: close } = useMutation({ mutationFn: closeTutorial });
  const moves = !matchMedia("(prefers-reduced-motion: reduce)").matches;
  const start = (page: number, cut: number) => {
    const { at: from, still } = FILMS[PAGES[page]].cuts[cut];
    return moves ? from : still;
  };
  const [time, play] = useClock(FILMS[PAGES[at]].length, start(0, 0), moves);
  const show = (page: number) => {
    setAt(page);
    play(start(page, 0));
  };
  const isLast = at === PAGES.length - 1;
  const goOn = () => (isLast ? close() : show(at + 1));
  useCarry();
  useEventListener("keydown", (event) => {
    if (event.key !== "Enter" || event.repeat) return;
    if (!(event.target instanceof HTMLButtonElement)) goOn();
  });

  return (
    <main className="tutorial" data-carry ref={fitWindow}>
      <Page
        name={PAGES[at]}
        settings={settings}
        time={time}
        onPlay={(cut) => play(start(at, cut))}
      />
      <footer data-carry>
        <nav aria-label={tutorial.title}>
          {PAGES.map((page, index) => (
            <button
              key={page}
              type="button"
              aria-label={tutorial[page]}
              title={tutorial[page]}
              aria-current={index === at ? "step" : undefined}
              onClick={() => show(index)}
            />
          ))}
        </nav>
        {at > 0 && (
          <button type="button" onClick={() => show(at - 1)}>
            {tutorial.back}
          </button>
        )}
        <button type="button" className="main" onClick={goOn}>
          {isLast ? tutorial.start : tutorial.next}
        </button>
      </footer>
    </main>
  );
}

interface PageProps {
  name: PageName;
  settings: Settings;
  time: number;
  /** 場面の順番を受け取る */
  onPlay: (cut: number) => void;
}

function Page({ name, settings, time, onPlay }: PageProps) {
  const texts = useTexts();
  const { tutorial } = texts;

  const [image, video] = [texts.settings.image, texts.settings.video];
  const capture = `${texts.menu.settings} › ${texts.settings.capture}`;
  const rows: Record<PageName, [string, ReactNode][]> = {
    shoot: [
      [image, <Keys key="image" shortcut={settings.imageShortcut} />],
      [video, <Keys key="video" shortcut={settings.shortcut} />],
      [tutorial.give, tutorial.drag],
      [tutorial.changeKeys, capture],
    ],
    agents: [],
    save: [
      [image, settings.imageFolderName],
      [video, settings.folderName],
      [tutorial.changeFolder, capture],
    ],
  };
  const now = FILMS[name].cuts.findLastIndex(({ at }) => time >= at);

  return (
    <>
      <svg key={name} className="stage" viewBox={`0 0 ${WIDTH} ${HEIGHT}`} aria-hidden="true">
        {name === "shoot" && (
          <Shoot t={time} image={settings.imageShortcut} video={settings.shortcut} />
        )}
        {name === "agents" && <Ask t={time} />}
        {name === "save" && <Save t={time} />}
      </svg>
      <div className="words" aria-live="polite">
        <h1>{tutorial[name]}</h1>
        <p>{tutorial[`${name}Text`]}</p>
      </div>
      {name === "agents" ? (
        <Register commands={settings.commands} />
      ) : (
        <div className="group cuts">
          {rows[name].map(([label, value], index) => (
            <button
              key={label}
              type="button"
              aria-current={index === now ? "true" : undefined}
              onClick={() => onPlay(index)}
            >
              <span>{label}</span>
              <span>{value}</span>
            </button>
          ))}
        </div>
      )}
    </>
  );
}

function Keys({ shortcut }: { shortcut: string }) {
  return keysOf(shortcut).map((key) => <kbd key={key}>{key}</kbd>);
}
