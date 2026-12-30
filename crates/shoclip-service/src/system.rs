use std::path::{Path, PathBuf};

use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::shortcut::Shortcut;

/// OS に頼むこと。テストでは偽物に替える。
pub trait System: Send + Sync {
    /// macOS が決めている場所。`~/Desktop` などを、文字列で組み立てない。
    fn desktop(&self) -> Option<PathBuf>;
    fn movies(&self) -> Option<PathBuf>;
    fn downloads(&self) -> Option<PathBuf>;

    /// フォルダを選んでもらい、閉じるまで待つ。取り消したら `None`。
    fn pick_folder(&self, now: &Path) -> Option<PathBuf>;

    /// 効かせるショートカットを、渡したものだけにして、登録できたものを返す。
    ///
    /// ほかのアプリも使っているキーは、断られずに両方で動く。
    fn use_shortcuts(&self, wanted: &[(Kind, &Shortcut)]) -> Vec<Kind>;

    /// OS の言語。
    fn language(&self) -> Language;

    fn opens_at_login(&self) -> bool;
    /// # Errors
    /// macOS が断ったとき。
    fn open_at_login(&self, opens: bool) -> Result<(), String>;

    /// 画面収録の許可を macOS に頼み、システム設定を開く。
    fn ask_permission(&self);
    /// アプリを開き直す。許可は、開き直した後から効く。
    fn reopen(&self);
    /// 許可の窓を閉じる。
    fn close_permission(&self);
}
