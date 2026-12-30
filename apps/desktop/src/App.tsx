import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { askSettings } from "./api";
import { useEventListener } from "./effects/useEventListener";
import { Permission } from "./permission/Permission";
import { type Pane, paneOf } from "./settings/Panes";
import { SettingsForm } from "./settings/SettingsForm";
import { textsOf } from "./languages";
import { TextsProvider } from "./texts";
import { Tutorial } from "./tutorial/Tutorial";

/** 窓と、設定のどこを出すかは、URL の `#` の後で決まる。アプリのメニューからも変わる。 */
export function App() {
  const [page, setPage] = useState(location.hash);
  useEventListener("hashchange", () => setPage(location.hash));
  // `hashchange` は遅れて届く。待つと、押した選択肢がいったん元に戻る。
  const show = (pane: Pane) => {
    setPage(`#${pane}`);
    location.hash = pane;
  };
  const { data: settings, refetch } = useQuery({
    queryKey: ["settings"],
    queryFn: () => askSettings({ type: "settings" }),
  });
  // システム設定で変えて戻ってきたら、すぐ反映する。
  useEventListener("focus", () => void refetch());
  if (!settings) return null;

  return (
    // 漢字の形は、言語によって違う。
    <div lang={settings.shownLanguage}>
      <TextsProvider value={textsOf(settings.shownLanguage)}>
        {page === "#permission" || page === "#reopen" ? (
          <Permission asked={page === "#reopen"} />
        ) : page === "#tutorial" ? (
          <Tutorial settings={settings} />
        ) : (
          <SettingsForm settings={settings} pane={paneOf(page)} onPane={show} />
        )}
      </TextsProvider>
    </div>
  );
}
