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

/** エージェントを選んで、登録のコマンドをコピーする。 */
export function Register() {
  const { agents } = useCopy();
  const { app } = useOs();
  const [chosen, choose] = useState(0);
  return (
    <>
      <fieldset className="tabs" aria-label={agents}>
        {AGENTS.map(({ name, icon }, index) => (
          <button
            key={name}
            type="button"
            aria-pressed={index === chosen}
            onClick={() => choose(index)}
          >
            <img src={`/agents/${icon}`} alt="" width={32} height={32} />
            {name}
          </button>
        ))}
      </fieldset>
      <Command>{`${AGENTS[chosen].add} shoclip -- ${app} mcp`}</Command>
    </>
  );
}
