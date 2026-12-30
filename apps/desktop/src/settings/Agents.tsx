import { useMutation } from "@tanstack/react-query";
import { type ReactNode, useState } from "react";
import { askCommand, type Scope, type Settings } from "../api";
import { useTexts } from "../texts";
import { AGENTS, CommandLine, NotRun, RunButton } from "./Command";
import { Group } from "./Group";
import { Switch } from "./Switch";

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
            <span>{AGENTS[one.agent]}</span>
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
  return (
    <div className="register">
      <CommandLine command={command[scope]} isCopied={isCopied} onCopy={onCopy} />
      <RunButton onRun={() => run.mutate({ type: "run-command", agent: command.agent, scope })}>
        {scope === "user" ? agents.run : agents.runIn}
      </RunButton>
      {run.isError && <NotRun />}
    </div>
  );
}
