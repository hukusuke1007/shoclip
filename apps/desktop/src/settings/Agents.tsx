import { useMutation } from "@tanstack/react-query";
import { type ReactNode, useState } from "react";
import { type Agent, askCommand, type Scope, type Settings } from "../api";
import { useTexts } from "../texts";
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
    <section aria-labelledby="mcp-title">
      <h2 id="mcp-title">MCP</h2>
      <Switch isOn={allows} onChange={onChange}>
        {agents.allow}
      </Switch>
      {note}
      {allows && <Commands commands={commands} />}
    </section>
  );
}

/** エージェントに登録するコマンド。写すか、ターミナルで実行する。 */
function Commands({ commands }: Pick<Props, "commands">) {
  const { agents } = useTexts();
  const [agent, setAgent] = useState<Agent>("claude");
  const [chosen, setChosen] = useState<Scope>("user");
  const copy = useMutation({ mutationFn: askCommand });
  const run = useMutation({ mutationFn: askCommand });
  const command = commands.find((one) => one.agent === agent);
  // プロジェクトに登録できないエージェントに替えても、選んだ範囲は覚えておく。
  const scope = command?.project ? chosen : "user";
  const forget = () => {
    copy.reset();
    run.reset();
  };
  return (
    <>
      <fieldset className="tabs" aria-label={agents.title}>
        {commands.map((one) => (
          <label key={one.agent}>
            <input
              type="radio"
              name="agent"
              checked={one.agent === agent}
              onChange={() => {
                forget();
                setAgent(one.agent);
              }}
            />
            {NAMES[one.agent]}
          </label>
        ))}
      </fieldset>
      <div className="command">
        {/* 選んでいないものも見えないまま重ね、一番長いコマンドの高さに揃える。 */}
        <div className="lines">
          {commands.flatMap((one) =>
            SCOPES.map((of) => (
              <code key={`${one.agent}-${of}`} hidden={one !== command || of !== scope}>
                {one[of]}
              </code>
            )),
          )}
        </div>
        <button
          type="button"
          className="mark"
          aria-label={copy.isSuccess ? agents.copied : agents.copy}
          title={copy.isSuccess ? agents.copied : agents.copy}
          onClick={() => copy.mutate({ type: "copy-command", agent, scope })}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path
              d={
                copy.isSuccess
                  ? "M3 8.5 6.5 12 13 4.5"
                  : "M7.2 5.5h4.6a1.7 1.7 0 0 1 1.7 1.7v4.6a1.7 1.7 0 0 1-1.7 1.7H7.2a1.7 1.7 0 0 1-1.7-1.7V7.2a1.7 1.7 0 0 1 1.7-1.7M10.5 3.6A1.6 1.6 0 0 0 9 2.5H4.2a1.7 1.7 0 0 0-1.7 1.7V9a1.6 1.6 0 0 0 1.1 1.5"
              }
            />
          </svg>
        </button>
      </div>
      <div className="row below">
        <fieldset className="segments" aria-label={agents.scope}>
          {SCOPES.map((one) => (
            <label key={one}>
              <input
                type="radio"
                name="scope"
                checked={one === scope}
                disabled={!command?.[one]}
                onChange={() => {
                  forget();
                  setChosen(one);
                }}
              />
              {one === "user" ? agents.everywhere : agents.project}
            </label>
          ))}
        </fieldset>
        <button
          type="button"
          className="run"
          onClick={() => run.mutate({ type: "run-command", agent, scope })}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M3 4.5 6.5 8 3 11.5M8.5 12H13" />
          </svg>
          {scope === "user" ? agents.run : agents.runIn}
        </button>
      </div>
      {run.isError && (
        <p className="note" role="alert">
          {agents.notRun}
        </p>
      )}
    </>
  );
}
