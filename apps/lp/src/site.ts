export const ORIGIN = "https://shoclip.pages.dev";

export const REPOSITORY = "https://github.com/hukusuke1007/shoclip";
export const LICENSE = `${REPOSITORY}/blob/main/LICENSE`;

/**
 * 配っているもの。Linux 版はまだない（docs/LINUX.md）。
 * 配り始めたら `linux` に URL を入れると、「準備中」が消えてボタンが出る。
 */
export const DOWNLOADS: { mac: string; linux?: string } = {
  mac: `${REPOSITORY}/releases/latest/download/ShoClip.dmg`,
};

/** Cloudflare Web Analytics のサイトの番号。ページに載る公開の値で、秘密ではない。サイトを公開するときに入れる。 */
export const ANALYTICS_TOKEN: string = "";

/** 押された回数を数えるボタン。名前は、集計の表にそのまま残る。 */
export const BUTTONS = ["mac-hero", "mac-end", "linux-hero", "linux-end"] as const;
export type Button = (typeof BUTTONS)[number];
