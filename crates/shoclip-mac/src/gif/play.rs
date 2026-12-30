//! GIF を、重ねた後の画面として1枚ずつ取り出す。

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::video::Picture;

pub(crate) struct Player {
    decoder: gif::Decoder<BufReader<File>>,
    pub size: (u32, u32),
    screen: Vec<u8>,
    hundredths: u64,
}

impl Player {
    pub fn open(file: &Path) -> Result<Self, String> {
        let file = File::open(file).map_err(|error| error.to_string())?;
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let decoder = options
            .read_info(BufReader::new(file))
            .map_err(|error| error.to_string())?;
        let size = (u32::from(decoder.width()), u32::from(decoder.height()));
        let screen = vec![0; size.0 as usize * size.1 as usize * 4];
        Ok(Self {
            decoder,
            size,
            screen,
            hundredths: 0,
        })
    }

    #[allow(clippy::cast_precision_loss)]
    pub fn next(&mut self) -> Result<Option<Picture>, String> {
        let Some(frame) = self
            .decoder
            .read_next_frame()
            .map_err(|error| error.to_string())?
        else {
            return Ok(None);
        };
        let (left, top, width) = (
            usize::from(frame.left),
            usize::from(frame.top),
            usize::from(frame.width),
        );
        let whole = self.size.0 as usize;
        for (at, color) in frame.buffer.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (left + at % width, top + at / width);
            let to = (y * whole + x) * 4;
            // 自分で書いた GIF だけを読むが、壊れたファイルでも止まらないようにする。
            if color[3] > 0
                && x < whole
                && let Some(to) = self.screen.get_mut(to..to + 4)
            {
                to.copy_from_slice(&[color[2], color[1], color[0], 255]);
            }
        }
        let seconds = self.hundredths as f64 / 100.0;
        self.hundredths += u64::from(frame.delay);
        Ok(Some(Picture {
            pixels: self.screen.clone(),
            seconds,
        }))
    }

    /// 読み終えた所までの長さ。
    #[allow(clippy::cast_precision_loss)]
    pub fn seconds(&self) -> f64 {
        self.hundredths as f64 / 100.0
    }
}
