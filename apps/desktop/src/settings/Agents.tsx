import { useMutation } from "@tanstack/react-query";
import { type Agent, copyCommand } from "../api";
import { useTexts } from "../texts";

const AGENTS: { agent: Agent; name: string }[] = [
  { agent: "claude", name: "Claude Code" },
  { agent: "codex", name: "Codex" },
  { agent: "agy", name: "agy" },
  { agent: "open-code", name: "OpenCode" },
  { agent: "grok", name: "Grok" },
];

interface Props {
  allows: boolean;
  onChange: (allows: boolean) => void;
}

/** エージェントが、MCP で直接撮るための設定。 */
export function Agents({ allows, onChange }: Props) {
  const { agents } = useTexts();
  const { mutate, isSuccess } = useMutation({ mutationFn: copyCommand });
  return (
    <section aria-labelledby="agents-title">
      <h2 id="agents-title">{agents.title}</h2>
      <label className="check">
        <input
          type="checkbox"
          checked={allows}
          onChange={(event) => onChange(event.target.checked)}
        />
        {agents.allow}
      </label>
      {allows && (
        <>
          <span className="name top">{agents.command}</span>
          <div className="links agents">
            {AGENTS.map(({ agent, name }) => (
              <button key={agent} type="button" onClick={() => mutate(agent)}>
                {name}
              </button>
            ))}
          </div>
          {isSuccess && <output className="hint">{agents.copied}</output>}
        </>
      )}
    </section>
  );
}
