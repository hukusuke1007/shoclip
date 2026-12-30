//! どのアプリを使っていても効くショートカット。
//!
//! Wayland では、どのキーにするかも、利用者がデスクトップの確認の窓と設定で決める。アプリは、初めに勧める
//! キーを伝えて、結び付いたキーを教わる。

use std::sync::{Mutex, MutexGuard, PoisonError};

use gtk::gio::{DBusConnection, DBusSignalFlags, SignalSubscription};
use gtk::glib::variant::ToVariant;
use gtk::glib::{Variant, VariantDict};

use crate::portal::{self, NAME, PATIENT, Refused, ask, begin, bus, end};

const INTERFACE: &str = "org.freedesktop.portal.GlobalShortcuts";

/// 頼むショートカット。
#[derive(Debug, Clone)]
pub struct Wanted {
    /// 押されたときに見分ける名前
    pub id: &'static str,
    /// 確認の窓に出る文
    pub text: String,
    /// 勧めるキー（`CTRL+SHIFT+6`）
    pub keys: String,
}

/// 結び付いているもの。
struct Bound {
    session: String,
    /// 名前と、画面に出すキーの書き方
    keys: Vec<(String, String)>,
    /// 受け取り。捨てると、届かなくなる
    _hears: [SignalSubscription; 2],
}

static BOUND: Mutex<Option<Bound>> = Mutex::new(None);

fn bound() -> MutexGuard<'static, Option<Bound>> {
    BOUND.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `id` に結び付いているキーの書き方（`Ctrl+Shift+6`）。
#[must_use]
pub fn keys(id: &str) -> Option<String> {
    let bound = bound();
    let mut keys = bound.as_ref()?.keys.iter();
    keys.find(|(own, _)| own == id)
        .map(|(_, keys)| keys.clone())
}

/// 結び付ける。初めてなら確認の窓が出て、答えるまで待つ。`pressed` と `changed` は、画面のスレッドで動く。
/// 断られたら `false` を返す。
///
/// # Errors
/// デスクトップが対応していないとき。
pub fn bind(
    wanted: &[Wanted],
    pressed: impl Fn(&str) + Send + Sync + 'static,
    changed: impl Fn() + Send + Sync + 'static,
) -> Result<bool, String> {
    match try_bind(wanted, pressed, changed) {
        Ok(()) => Ok(true),
        Err(Refused::ByUser) => Ok(false),
        Err(Refused::Failed(why)) => Err(why),
    }
}

fn try_bind(
    wanted: &[Wanted],
    pressed: impl Fn(&str) + Send + Sync + 'static,
    changed: impl Fn() + Send + Sync + 'static,
) -> Result<(), Refused> {
    let session = begin(INTERFACE)?;
    let named = |one: &Wanted| {
        let about = VariantDict::new(None);
        about.insert("description", &one.text);
        about.insert("preferred_trigger", &one.keys);
        (one.id, about)
    };
    let all: Vec<_> = wanted.iter().map(named).collect();
    let first = [portal::path(&session)?, all.to_variant(), "".to_variant()];
    let answer = ask(INTERFACE, "BindShortcuts", &first, &[], PATIENT);
    let made = answer.and_then(|answer| {
        let hears = [
            hear(&bus()?, "Activated", move |more| {
                if let Some(id) = more.str() {
                    pressed(id);
                }
            }),
            hear(&bus()?, "ShortcutsChanged", move |more| {
                if let Some(bound) = &mut *bound() {
                    bound.keys = read(more);
                }
                changed();
            }),
        ];
        let keys = answer.lookup_value("shortcuts", None);
        Ok(Bound {
            session: session.clone(),
            keys: keys.map(|keys| read(&keys)).unwrap_or_default(),
            _hears: hears,
        })
    });
    let made = made.inspect_err(|_| end(&session))?;
    let old = bound().replace(made);
    if let Some(old) = old {
        end(&old.session);
    }
    Ok(())
}

/// 今の結び付きについての知らせを受ける。どの知らせでも、`next` には2つ目の引数を渡す。
fn hear(
    bus: &DBusConnection,
    signal: &str,
    next: impl Fn(&Variant) + Send + Sync + 'static,
) -> SignalSubscription {
    // 画面のスレッドの順番待ちに入るように、専用の待ち列を作らずに頼む。
    bus.subscribe_to_signal(
        Some(NAME),
        Some(INTERFACE),
        Some(signal),
        None,
        None,
        DBusSignalFlags::NONE,
        move |signal| {
            let session = signal.parameters.child_value(0);
            let is_ours = bound()
                .as_ref()
                .is_some_and(|bound| session.str() == Some(&bound.session));
            if is_ours {
                next(&signal.parameters.child_value(1));
            }
        },
    )
}

fn read(shortcuts: &Variant) -> Vec<(String, String)> {
    let one = |one: Variant| {
        let id = one.child_value(0).str()?.to_owned();
        let about = VariantDict::new(Some(&one.child_value(1)));
        let keys: String = about.lookup("trigger_description").ok().flatten()?;
        (!keys.is_empty()).then(|| (id, written(&keys)))
    };
    shortcuts.iter().filter_map(one).collect()
}

/// GNOME は「<Shift><Control>6 を押す」のように、キーを文にして教える。キーだけを、画面に出す書き方にする。
fn written(trigger: &str) -> String {
    let Some(keys) = trigger
        .split_whitespace()
        .find(|part| part.starts_with('<'))
    else {
        return trigger.to_owned();
    };
    let mut held: Vec<_> = keys.split_inclusive('>').collect();
    let key = held.pop_if(|last| !last.ends_with('>')).unwrap_or_default();
    let names = [
        ("<Control>", "Ctrl"),
        ("<Primary>", "Ctrl"),
        ("<Alt>", "Alt"),
        ("<Shift>", "Shift"),
        ("<Super>", "Super"),
    ];
    let names = names.into_iter().filter(|(name, _)| held.contains(name));
    let mut written: Vec<_> = names.map(|(_, name)| name.to_owned()).collect();
    written.push(if key.chars().count() == 1 {
        key.to_uppercase()
    } else {
        key.to_owned()
    });
    written.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trigger_is_written_as_keys() {
        for (trigger, keys) in [
            ("<Shift><Control>6 を押す", "Ctrl+Shift+6"),
            ("Press <Super><Alt>r", "Alt+Super+R"),
            ("Press <Control>Print", "Ctrl+Print"),
            ("Press F9", "Press F9"),
        ] {
            assert_eq!(written(trigger), keys);
        }
    }
}
