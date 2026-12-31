import type { ReactNode } from "react";
import type { Agent } from "../api";
import { CHECK } from "../marks";
import { useTexts } from "../texts";

/** 登録できるエージェントの名前 */
export const AGENTS: Record<Agent, string> = {
  codex: "Codex",
  claude: "Claude Code",
  agy: "Antigravity",
  grok: "Grok Build",
  "open-code": "OpenCode",
};

const COPY =
  "M7.2 5.5h4.6a1.7 1.7 0 0 1 1.7 1.7v4.6a1.7 1.7 0 0 1-1.7 1.7H7.2a1.7 1.7 0 0 1-1.7-1.7V7.2a1.7 1.7 0 0 1 1.7-1.7M10.5 3.6A1.6 1.6 0 0 0 9 2.5H4.2a1.7 1.7 0 0 0-1.7 1.7V9a1.6 1.6 0 0 0 1.1 1.5";

interface CommandLineProps {
  command: string;
  isCopied: boolean;
  onCopy: () => void;
}

/** シェルに貼る1行と、それを写すボタン。 */
export function CommandLine({ command, isCopied, onCopy }: CommandLineProps) {
  const { agents } = useTexts();
  const name = isCopied ? agents.copied : agents.copy;
  return (
    <div className="command">
      <code>{command}</code>
      <button type="button" className="mark" aria-label={name} title={name} onClick={onCopy}>
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d={isCopied ? CHECK : COPY} />
        </svg>
      </button>
    </div>
  );
}

export function RunButton({ onRun, children }: { onRun: () => void; children: ReactNode }) {
  return (
    <button type="button" className="run" onClick={onRun}>
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M3 4.5 6.5 8 3 11.5M8.5 12H13" />
      </svg>
      {children}
    </button>
  );
}

/** ターミナルを開けなかったとき。 */
export function NotRun() {
  const { agents } = useTexts();
  return (
    <p className="note" role="alert">
      {agents.notRun}
    </p>
  );
}
