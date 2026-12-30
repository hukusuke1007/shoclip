import { useTexts } from "@app/texts";
import { useState } from "react";

/** コピーできるコマンド */
export function Command({ children }: { children: string }) {
  const { agents } = useTexts();
  const [copied, setCopied] = useState("");
  const copy = async () => {
    await navigator.clipboard.writeText(children);
    setCopied(children);
    setTimeout(() => setCopied(""), 1500);
  };
  return (
    <div className="command">
      <code>{children}</code>
      <button type="button" onClick={copy}>
        {copied === children ? agents.copied : agents.copy}
      </button>
    </div>
  );
}
