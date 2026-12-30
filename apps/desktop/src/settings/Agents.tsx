import { useMutation } from "@tanstack/react-query";
import { type ReactNode, useState } from "react";
import { type Agent, askCommand, type Scope, type Settings } from "../api";
import { useTexts } from "../texts";
import { Group } from "./Group";
import { Switch } from "./Switch";

const NAMES: Record<Agent, string> = {
  claude: "Claude Code",
  codex: "Codex",
  agy: "agy",
  "open-code": "OpenCode",
  grok: "Grok",
};

const SCOPES = ["user", "project"] as const;

interface Props {
  allows: boolean;
  commands: Settings["commands"];
  onChange: (allows: boolean) => void;
  note: ReactNode;
}

/** エージェントが、MCP で直接撮るための設定。 */
export function Agents({ allows, commands, onChange, note }: Props) {
  const { agents } = useTexts();
  return (
    <>
      <Group>
        <Switch isOn={allows} onChange={onChange}>
          {agents.allow}
        </Switch>
        {note}
      </Group>
      {allows && <Register commands={commands} />}
    </>
  );
}

/** 登録するエージェントの一覧。行ごとに開け閉めして、コマンドを見せる。 */
function Register({ commands }: Pick<Props, "commands">) {
  const { agents } = useTexts();
  const [scope, setScope] = useState<Scope>("user");
  // クリップボードは1つなので、「コピー済み」は最後に写したものにだけ出す。
  const copy = useMutation({ mutationFn: askCommand });
  const copied = copy.isSuccess ? copy.variables : null;
  const scopes = (
    <fieldset className="segments" aria-label={agents.scope}>
      {SCOPES.map((one) => (
        <label key={one}>
          <input type="radio" name="scope" checked={one === scope} onChange={() => setScope(one)} />
          {one === "user" ? agents.everywhere : agents.project}
        </label>
      ))}
    </fieldset>
  );
  return (
    <Group title={agents.register} aside={scopes}>
      {commands.map((one, index) => (
        <details key={one.agent} open={index === 0}>
          <summary className="row">
            <span>{NAMES[one.agent]}</span>
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="m6 3.5 4.5 4.5L6 12.5" />
            </svg>
          </summary>
          {/* 登録先を替えたら、前の失敗は消す。 */}
          <Command
            key={scope}
            command={one}
            scope={scope}
            isCopied={copied?.agent === one.agent && copied.scope === scope}
            onCopy={() => copy.mutate({ type: "copy-command", agent: one.agent, scope })}
          />
        </details>
      ))}
    </Group>
  );
}

interface CommandProps {
  command: Settings["commands"][number];
  scope: Scope;
  isCopied: boolean;
  onCopy: () => void;
}

/** エージェントに登録するコマンド。写すか、ターミナルで実行する。 */
function Command({ command, scope, isCopied, onCopy }: CommandProps) {
  const { agents } = useTexts();
  const run = useMutation({ mutationFn: askCommand });
  const canRegister = Boolean(command[scope]);
  const copyName = isCopied ? agents.copied : agents.copy;
  return (
    <div className="register">
      <div className="command">
        {/* 選んでいないほうも見えないまま重ね、登録先を替えても高さが変わらないようにする。 */}
        <div className="lines">
          {SCOPES.map((of) => (
            <code key={of} hidden={of !== scope || !canRegister}>
              {command[of]}
            </code>
          ))}
          {!canRegister && <span>{agents.onlyEverywhere}</span>}
        </div>
        <button
          type="button"
          className="mark"
          aria-label={copyName}
          title={copyName}
          disabled={!canRegister}
          onClick={onCopy}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              d={
                isCopied
                  ? "M3 8.5 6.5 12 13 4.5"
                  : "M7.2 5.5h4.6a1.7 1.7 0 0 1 1.7 1.7v4.6a1.7 1.7 0 0 1-1.7 1.7H7.2a1.7 1.7 0 0 1-1.7-1.7V7.2a1.7 1.7 0 0 1 1.7-1.7M10.5 3.6A1.6 1.6 0 0 0 9 2.5H4.2a1.7 1.7 0 0 0-1.7 1.7V9a1.6 1.6 0 0 0 1.1 1.5"
              }
            />
          </svg>
        </button>
      </div>
      <button
        type="button"
        className="run"
        disabled={!canRegister}
        onClick={() => run.mutate({ type: "run-command", agent: command.agent, scope })}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="M3 4.5 6.5 8 3 11.5M8.5 12H13" />
        </svg>
        {scope === "user" ? agents.run : agents.runIn}
      </button>
      {run.isError && (
        <p className="note" role="alert">
          {agents.notRun}
        </p>
      )}
    </div>
  );
}
