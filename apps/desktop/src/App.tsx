import { useQuery } from "@tanstack/react-query";
import { askSettings } from "./api";
import { Permission } from "./permission/Permission";
import { SettingsForm } from "./settings/SettingsForm";
import { TextsProvider, textsOf } from "./texts";

/** `page` は、開く窓。設定か、許可（`#permission`、頼んだ後なら `#reopen`） */
export function App({ page }: { page: string }) {
  const { data: settings } = useQuery({
    queryKey: ["settings"],
    queryFn: () => askSettings({ type: "settings" }),
  });
  if (!settings) return null;

  return (
    // 漢字の形は、言語によって違う。
    <div lang={settings.shownLanguage}>
      <TextsProvider value={textsOf(settings.shownLanguage)}>
        {page === "#settings" || page === "" ? (
          <SettingsForm settings={settings} />
        ) : (
          <Permission asked={page === "#reopen"} />
        )}
      </TextsProvider>
    </div>
  );
}
