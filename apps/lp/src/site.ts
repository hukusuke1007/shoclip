export const ORIGIN = "https://shoclip.pages.dev";

export const REPOSITORY = "https://github.com/hukusuke1007/shoclip";
export const LICENSE = `${REPOSITORY}/blob/main/LICENSE`;

const LATEST = `${REPOSITORY}/releases/latest/download`;
/** 配っているもの */
export const DOWNLOADS = {
  mac: `${LATEST}/ShoClip.dmg`,
  x64: `${LATEST}/ShoClip-linux-x64.deb`,
  arm64: `${LATEST}/ShoClip-linux-arm64.deb`,
};

/** Cloudflare Web Analytics のサイトの番号。ページに載る公開の値で、秘密ではない。サイトを公開するときに入れる。 */
export const ANALYTICS_TOKEN: string = "";

/** 押された回数を数えるボタン。名前は、集計の表にそのまま残る。 */
export const BUTTONS = ["mac-hero", "mac-end", "linux-hero", "linux-end"] as const;
export type Button = (typeof BUTTONS)[number];
