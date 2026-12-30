//! 知らせに出す縮小画像。

use std::path::Path;
use std::sync::Arc;

use shoclip_core::limits::PREVIEW_SIDE;

use crate::film::Film;
use crate::pixels::Image;
use crate::still::{load, save};

/// 縮小画像の長いほうの辺。2倍の画面で、知らせの幅に足りる。
const SIDE: f64 = 432.0;

/// エージェントに見せる大きさに縮めて、`to` に PNG で書く。書けたら `true` を返す。
#[must_use]
pub fn preview(file: &Path, to: &Path) -> bool {
    load(file).is_some_and(|image| save(&image.within(PREVIEW_SIDE), to))
}

/// 知らせに出す、小さな1枚目。
#[derive(Clone)]
pub struct Thumbnail {
    image: Arc<Image>,
    /// 動画の長さ
    seconds: Option<f64>,
}

impl Thumbnail {
    /// 動画からも、画像からも作る。
    #[must_use]
    pub fn of(file: &Path) -> Option<Self> {
        if file.extension().is_none_or(|kind| kind != "mp4") {
            return load(file).map(Self::still);
        }
        let film = Film::open(file)
            .inspect_err(|error| eprintln!("縮小画像を作れませんでした: {error:?}"))
            .ok()?;
        let image = film.at(0.0).ok()??;
        Some(Self {
            seconds: Some(film.seconds),
            ..Self::still(image)
        })
    }

    pub(crate) fn still(image: Image) -> Self {
        Self {
            image: Arc::new(image.within(SIDE)),
            seconds: None,
        }
    }

    #[must_use]
    pub fn image(&self) -> &Image {
        &self.image
    }

    #[must_use]
    pub const fn seconds(&self) -> Option<f64> {
        self.seconds
    }
}
