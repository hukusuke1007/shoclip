import { useMutation } from "@tanstack/react-query";
import { type ReactNode, useState } from "react";
import { type Agent, copyCommand, type Settings } from "../api";
import { useTexts } from "../texts";
import { type Choice, Popup } from "./Popup";
import { Switch } from "./Switch";

const AGENTS: Choice<Agent>[] = [
  { value: "claude", text: "Claude Code" },
  { value: "codex", text: "Codex" },
  { value: "agy", text: "agy" },
  { value: "open-code", text: "OpenCode" },
  { value: "grok", text: "Grok" },
];

interface Props {
  allows: boolean;
  commands: Settings["commands"];
  onChange: (allows: boolean) => void;
  note: ReactNode;
}

/** エージェントが、MCP で直接撮るための設定。 */
export function Agents({ allows, commands, onChange, note }: Props) {
  const { agents } = useTexts();
  const [agent, setAgent] = useState<Agent>("claude");
  const { mutate, isSuccess, reset } = useMutation({ mutationFn: copyCommand });
  return (
    <section aria-labelledby="mcp-title">
      <h2 id="mcp-title">MCP</h2>
      <Switch isOn={allows} onChange={onChange}>
        {agents.allow}
      </Switch>
      {allows && (
        <>
          <div className="row">
            <label htmlFor="agent">{agents.command}</label>
            <Popup
              id="agent"
              value={agent}
              choices={AGENTS}
              onChange={(chosen) => {
                reset();
                setAgent(chosen);
              }}
            />
            <button type="button" onClick={() => mutate(agent)}>
              {agents.copy}
            </button>
          </div>
          <code className="command">{commands.find((one) => one.agent === agent)?.text}</code>
          {isSuccess && <output className="hint">{agents.copied}</output>}
        </>
      )}
      {note}
    </section>
  );
}
