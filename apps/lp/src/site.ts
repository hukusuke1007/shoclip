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
