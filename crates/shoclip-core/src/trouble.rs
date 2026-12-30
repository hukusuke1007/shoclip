/// 撮れなかった理由。文は、出すときに画面の言語で決める。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// 撮るディスプレイがない
    NoScreen,
    /// OS から画像が届かない
    NoPicture,
    NotWritten,
    /// この大きさ、またはこの OS では、動画にできない
    Unsupported,
    /// ディスクの空きが足りない
    Full,
    /// OS が返した説明
    Os(String),
}
