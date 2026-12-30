import { useMutation } from "@tanstack/react-query";
import { useState } from "react";
import { type Agent, askCommand, type Settings } from "../api";
import { AGENTS, CommandLine, NotRun, RunButton } from "../settings/Command";
import { useTexts } from "../texts";

/** エージェントを選び、その場で MCP を登録する。登録先は「全体」だけにし、ほかは設定に任せる。 */
export function Register({ commands }: Pick<Settings, "commands">) {
  const { agents } = useTexts();
  const [agent, setAgent] = useState<Agent>("claude");
  const copy = useMutation({ mutationFn: askCommand });
  const run = useMutation({ mutationFn: askCommand });
  const command = commands.find((one) => one.agent === agent);
  return (
    <div className="register">
      <div className="agents">
        <fieldset className="segments" aria-label={agents.title}>
          {commands.map((one) => (
            <label key={one.agent}>
              <input
                type="radio"
                name="agent"
                checked={one.agent === agent}
                onChange={() => setAgent(one.agent)}
              />
              {AGENTS[one.agent]}
            </label>
          ))}
        </fieldset>
        <RunButton onRun={() => run.mutate({ type: "run-command", agent, scope: "user" })}>
          {agents.run}
        </RunButton>
      </div>
      {command && (
        <CommandLine
          command={command.user}
          isCopied={copy.isSuccess && copy.variables.agent === agent}
          onCopy={() => copy.mutate({ type: "copy-command", agent, scope: "user" })}
        />
      )}
      {run.isError && run.variables.agent === agent && <NotRun />}
    </div>
  );
}
