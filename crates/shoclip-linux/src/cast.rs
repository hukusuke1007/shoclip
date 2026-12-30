//! 画面を受け取る口。撮っている間だけ開く。

use std::os::fd::OwnedFd;
use std::sync::{Mutex, PoisonError};

use gtk::gio::prelude::*;
use gtk::gio::{DBusCallFlags, UnixFDList};
use gtk::glib::variant::ToVariant;
use gtk::glib::{Variant, VariantDict, VariantTy};
use shoclip_core::trouble::Trouble;

use crate::monitors::{self, Monitor};
use crate::permission;
use crate::portal::{self, NONE, PATIENT, Refused, SOON};

const INTERFACE: &str = "org.freedesktop.portal.ScreenCast";
/// 窓ではなく、ディスプレイを撮る。
const MONITOR: u32 = 1;
/// 利用者が取り消すまで、許可を続ける。
const UNTIL_REVOKED: u32 = 2;

/// カーソルを写すか。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cursor {
    Hidden = 1,
    Shown = 2,
}

/// 1つのディスプレイの映像。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stream {
    pub node: u32,
    /// すべての画面を通した位置と大きさ。窓口が教えないこともある
    position: Option<(i32, i32)>,
    size: Option<(i32, i32)>,
}

pub(crate) struct Cast {
    session: String,
    streams: Vec<Stream>,
}

impl Drop for Cast {
    fn drop(&mut self) {
        portal::end(&self.session);
    }
}

impl Cast {
    /// 許してもらっていれば、すぐに開く。まだなら、確認の窓に答えるのを待つ。
    pub fn open(cursor: Cursor) -> Result<Self, Refused> {
        // 合言葉は1回しか使えない。同時に撮り始めても、1つずつ使う。
        static ONE: Mutex<()> = Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);

        let session = portal::begin(INTERFACE)?;
        let mut cast = Self {
            session,
            streams: Vec::new(),
        };
        let handle = portal::path(&cast.session)?;
        let mut options = vec![
            ("types", MONITOR.to_variant()),
            ("cursor_mode", (cursor as u32).to_variant()),
            ("persist_mode", UNTIL_REVOKED.to_variant()),
            ("multiple", (monitors::all().len() > 1).to_variant()),
        ];
        if let Some(token) = permission::token() {
            options.push(("restore_token", token.to_variant()));
        }
        portal::ask(
            INTERFACE,
            "SelectSources",
            std::slice::from_ref(&handle),
            &options,
            SOON,
        )?;
        let begun = portal::ask(INTERFACE, "Start", &[handle, "".to_variant()], &[], PATIENT)?;
        let token = begun.lookup::<String>("restore_token").ok().flatten();
        permission::keep(token.as_deref());
        cast.streams = streams(&begun);
        Ok(cast)
    }

    /// `monitor` を撮る口を開く。前に許してもらった中になければ、選び直してもらう。
    pub fn of(monitor: &Monitor, cursor: Cursor) -> Result<(Self, Stream), Trouble> {
        let cast = Self::open(cursor)?;
        if let Some(stream) = cast.find(monitor) {
            return Ok((cast, stream));
        }
        drop(cast);
        permission::forget();
        let cast = Self::open(cursor)?;
        let stream = cast.find(monitor).ok_or(Trouble::NoScreen)?;
        Ok((cast, stream))
    }

    fn find(&self, monitor: &Monitor) -> Option<Stream> {
        pick(&self.streams, monitor, monitors::all().len() == 1)
    }

    /// 映像を受け取る PipeWire への口。
    pub fn remote(&self) -> Result<OwnedFd, Trouble> {
        let bus = portal::bus()?;
        let arguments = (portal::path(&self.session)?, VariantDict::new(None).end());
        let (answer, fds) = bus
            .call_with_unix_fd_list_sync(
                Some(portal::NAME),
                "/org/freedesktop/portal/desktop",
                INTERFACE,
                "OpenPipeWireRemote",
                Some(&Variant::tuple_from_iter([arguments.0, arguments.1])),
                Some(VariantTy::new("(h)").map_err(|error| Trouble::Os(error.to_string()))?),
                DBusCallFlags::NONE,
                portal::milliseconds(SOON),
                None::<&UnixFDList>,
                NONE,
            )
            .map_err(Refused::from)?;
        let at = answer
            .child_value(0)
            .get::<gtk::glib::variant::Handle>()
            .map_or(0, |handle| handle.0);
        let fd = fds.and_then(|fds| fds.get(at).ok());
        fd.ok_or(Trouble::NoPicture)
    }
}

fn streams(begun: &VariantDict) -> Vec<Stream> {
    let Some(all) = begun.lookup_value("streams", None) else {
        return Vec::new();
    };
    let read = |one: Variant| {
        let (node, known): (u32, VariantDict) = one.get()?;
        let pair = |name| known.lookup::<(i32, i32)>(name).ok().flatten();
        Some(Stream {
            node,
            position: pair("position"),
            size: pair("size"),
        })
    };
    all.iter().filter_map(read).collect()
}

/// `monitor` の映像。位置で見分け、分からなければ、ほかに間違えようがないときだけ選ぶ。
fn pick(streams: &[Stream], monitor: &Monitor, is_only: bool) -> Option<Stream> {
    let same = |stream: &&Stream| stream.position == monitor.logical;
    if monitor.logical.is_some()
        && let Some(stream) = streams.iter().find(same)
    {
        return Some(*stream);
    }
    let [only] = streams else { return None };
    let is_unplaced = only.position.is_none() || monitor.logical.is_none();
    (is_only || is_unplaced).then_some(*only)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shoclip_core::geometry::Rect;

    fn stream(node: u32, position: Option<(i32, i32)>) -> Stream {
        Stream {
            node,
            position,
            size: None,
        }
    }

    fn monitor(logical: Option<(i32, i32)>) -> Monitor {
        Monitor {
            id: 1,
            place: Rect::new(0.0, 0.0, 1920.0, 1080.0),
            area: Rect::new(0.0, 0.0, 1920.0, 1080.0),
            scale: 1.0,
            logical,
        }
    }

    #[test]
    fn the_stream_is_chosen_by_its_place() {
        let two = [stream(5, Some((0, 0))), stream(6, Some((1920, 0)))];
        let node = |streams: &[Stream], at, is_only| {
            pick(streams, &monitor(at), is_only).map(|stream| stream.node)
        };
        assert_eq!(node(&two, Some((1920, 0)), false), Some(6));
        // 許してもらっていないディスプレイを、別のもので済ませない。
        assert_eq!(node(&two[..1], Some((1920, 0)), false), None);
        assert_eq!(node(&two, None, false), None);
        // 1枚だけなら、位置が違って見えても間違えない。
        assert_eq!(node(&two[..1], Some((7, 7)), true), Some(5));
        assert_eq!(node(&[stream(9, None)], Some((1920, 0)), false), Some(9));
    }
}
