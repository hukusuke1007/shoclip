use std::path::{Path, PathBuf};
use std::sync::Arc;

use shoclip_core::attach::Place;
use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::shortcut::Shortcut;

use crate::request::Failure;
use crate::update::Offer;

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

    /// macOS のスクリーンショットが使っているか。使っている間は、登録できてもこのアプリに届かない。
    fn is_used_by_system(&self, shortcut: &Shortcut) -> bool;
    /// システム設定の、macOS のショートカットの画面を開く。
    fn open_keyboard(&self);

    /// OS の言語。
    fn language(&self) -> Language;

    fn opens_at_login(&self) -> bool;
    /// # Errors
    /// macOS が断ったとき。
    fn open_at_login(&self, opens: bool) -> Result<(), String>;

    /// 画面収録の許可を macOS に頼み、システム設定を開く。
    fn ask_permission(&self);
    /// アプリを開き直す。撮っている途中なら、保存が終わるのを待つ。
    ///
    /// 許可と更新は、開き直した後から効く。
    fn reopen(&self);
    /// 許可の窓を閉じる。
    fn close_permission(&self);

    /// 今終わると、撮ったものを失うか。
    fn is_busy(&self) -> bool;

    /// 動いている版。
    fn version(&self) -> String;
    /// 自分を入れ替えられる形で動いているか。開発中の実行ファイルは入れ替えられない。
    fn can_update(&self) -> bool;
    /// 今より新しい版を調べる。
    ///
    /// # Errors
    /// 配布元につながらないとき。
    fn find_update(&self) -> Result<Option<Arc<dyn Offer>>, Failure>;

    /// エージェントからの頼みごとを受け付ける、またはやめる。
    ///
    /// # Errors
    /// 受付を作れないとき。
    fn serve_agents(&self, allows: bool) -> Result<(), String>;
    /// `place` への添付に、macOS の許可が足りないか。入っていないアプリなら `false`。
    fn lacks_attach(&self, place: Place) -> bool;
    /// 許可を、利用者がシステム設定で足す macOS か。頼んでも、ダイアログが出ない。
    fn adds_by_hand(&self) -> bool;
    /// 添付の許可を macOS に頼む。
    fn ask_attach(&self);
    /// 許可を頼み直し、システム設定の、その許可の画面を開く。
    fn open_attach(&self);
    /// アプリの絵（PNG）。入っていなければ `None`。
    fn app_icon(&self, place: Place) -> Option<Vec<u8>>;
    /// 動いているプログラムの場所。
    fn program(&self) -> Option<PathBuf>;
    /// クリップボードに文字を入れる。
    fn copy_text(&self, text: &str);

    /// 既定のブラウザーで開く。
    fn open_page(&self, url: &'static str);
}
