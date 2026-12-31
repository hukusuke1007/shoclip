import { useState } from "react";
import { useCopy } from "../copy";
import { useOs } from "../os";
import { Command } from "./Command";

/** アプリの設定の「エージェント」と同じ順、同じコマンド */
const AGENTS = [
  { name: "Codex", icon: "codex.webp", add: "codex mcp add" },
  { name: "Claude Code", icon: "claude-code.webp", add: "claude mcp add --scope user" },
  { name: "Antigravity", icon: "agy.webp", add: "agy mcp add" },
  { name: "Grok Build", icon: "grok.svg", add: "grok mcp add --scope user" },
  { name: "OpenCode", icon: "opencode.svg", add: "opencode mcp add --global" },
];

/** つなげるエージェント */
export function AgentIcons() {
  const { agents } = useCopy();
  return (
    <div className="agents">
      <span id="agents">{agents}</span>
      <ul aria-labelledby="agents">
        {AGENTS.map(({ name, icon }) => (
          <li key={name}>
            <img src={`/agents/${icon}`} alt={name} title={name} width={48} height={48} />
          </li>
        ))}
      </ul>
    </div>
  );
}

/** エージェントを選んで、登録のコマンドをコピーする。 */
export function Register() {
  const { app } = useOs();
  const [chosen, choose] = useState(0);
  return (
    <>
      <div className="tabs">
        {AGENTS.map(({ name, icon }, index) => (
          <button
            key={name}
            type="button"
            aria-pressed={index === chosen}
            onClick={() => choose(index)}
          >
            <img src={`/agents/${icon}`} alt="" width={24} height={24} />
            {name}
          </button>
        ))}
      </div>
      <Command>{`${AGENTS[chosen].add} shoclip -- ${app} mcp`}</Command>
    </>
  );
}
