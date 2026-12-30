import { useState } from "react";
import { useCopy } from "../copy";
import { Command } from "./Command";

/** 登録するもの。Linux 版を配り始めたら、置き場所が変わる。 */
const APP = "shoclip -- /Applications/ShoClip.app/Contents/MacOS/shoclip mcp";
/** アプリの設定の「エージェント」と同じ順、同じコマンド */
const AGENTS = [
  { name: "Claude Code", icon: "claude-code.webp", add: "claude mcp add --scope user" },
  { name: "Codex", icon: "codex.webp", add: "codex mcp add" },
  { name: "agy", icon: "agy.webp", add: "agy mcp add" },
  { name: "OpenCode", icon: "opencode.webp", add: "opencode mcp add --global" },
  { name: "Grok", icon: "grok.svg", add: "grok mcp add --scope user" },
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
      <Command>{`${AGENTS[chosen].add} ${APP}`}</Command>
    </>
  );
}
