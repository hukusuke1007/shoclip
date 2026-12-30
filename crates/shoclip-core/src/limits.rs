//! 扱う上限。理由は docs/REQUIREMENTS.md の「上限」に書く。

use std::time::Duration;

use crate::settings::Format;

/// これより小さいドラッグは、押しただけとみなす（ポイント）。
pub const MIN_SIDE: f64 = 16.0;

/// 動画の大きさの上限（ピクセル）。縦長なら縦横を入れ替える。
pub const VIDEO_BOX: (u32, u32) = (1920, 1200);

/// GIF の長いほうの辺の上限（ピクセル）。
pub const GIF_SIDE: u32 = 1000;

/// エージェントに見せる画像の、長いほうの辺（ピクセル）。多くの AI が、これより大きい画像を縮めてから見る。
pub const PREVIEW_SIDE: f64 = 1568.0;

/// 録画中のディスクの空きがこれより減ったら、止めて保存する（バイト）。使い切ると、撮れた分も書き終えられない。
pub const SPARE_BYTES: u64 = 500_000_000;

/// 録画の長さの上限。届いたら止めて、そこまでを保存する。
#[must_use]
pub const fn longest(format: Format) -> Duration {
    match format {
        Format::Mp4 => Duration::from_secs(10 * 60),
        Format::Gif => Duration::from_secs(60),
    }
}
