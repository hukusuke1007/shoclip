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
export const ANALYTICS_TOKEN: string = "a94b9e3a2aa54cbb82a9786231447aaf";
