/** アプリと同じ9言語 */
export const LOCALES = ["en", "fr", "pt", "it", "es", "ja", "ko", "zh-Hans", "zh-Hant"] as const;
export type Locale = (typeof LOCALES)[number];

/** 言語ごとのトップページの場所。英語は `/`、ほかは `/ja/` のようになる。 */
export const homeOf = (locale: Locale) => (locale === "en" ? "/" : `/${locale.toLowerCase()}/`);

/** プライバシーポリシーは英語と日本語だけにある。 */
export const POLICIES = ["en", "ja"] as const;
export type PolicyLocale = (typeof POLICIES)[number];
export const policyOf = (locale: Locale) => (locale === "ja" ? "/ja/privacy" : "/privacy");
