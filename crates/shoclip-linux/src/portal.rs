//! デスクトップの窓口（xdg-desktop-portal）に頼む。
//!
//! Wayland では、画面を撮ることも、ほかのアプリを使っている間のキーを受け取ることも、ここを通して
//! 利用者に許してもらう。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use gtk::gio::{
    self, BusType, Cancellable, DBusCallFlags, DBusConnection, DBusConnectionFlags, DBusMessage,
    DBusMessageFlags, DBusSendMessageFlags, DBusSignalFlags,
};
use gtk::glib::variant::{ObjectPath, ToVariant};
use gtk::glib::{self, MainContext, Variant, VariantDict};
use shoclip_core::trouble::Trouble;

/// アプリの ID。同じ名前の .desktop が入っていないと、窓口がアプリを見分けられない。
pub const APP: &str = "app.product.shoclip";

pub(crate) const NAME: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// 利用者を待たない頼みごとの、返事を待つ長さ。
pub(crate) const SOON: Duration = Duration::from_secs(10);
/// 確認の窓に答えるのを待つ長さ。
pub(crate) const PATIENT: Duration = Duration::from_secs(120);

pub(crate) const NONE: Option<&Cancellable> = None;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refused {
    /// 利用者が断った、または時間内に答えなかった
    ByUser,
    Failed(String),
}

impl From<glib::Error> for Refused {
    fn from(error: glib::Error) -> Self {
        Self::Failed(error.message().to_owned())
    }
}

impl From<Refused> for Trouble {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::ByUser => Self::NoPicture,
            Refused::Failed(why) => Self::Os(why),
        }
    }
}

/// 窓口専用の接続。
///
/// どのアプリかは接続ごとに、最初の頼みごとより前に名乗る。GTK などと同じ接続では、先に使われていることがある。
pub(crate) fn bus() -> Result<DBusConnection, Refused> {
    static BUS: Mutex<Option<DBusConnection>> = Mutex::new(None);
    let mut bus = BUS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(bus) = bus.as_ref().filter(|bus| !bus.is_closed()) {
        return Ok(bus.clone());
    }
    let address = gio::dbus_address_get_for_bus_sync(BusType::Session, NONE)?;
    let flags =
        DBusConnectionFlags::AUTHENTICATION_CLIENT | DBusConnectionFlags::MESSAGE_BUS_CONNECTION;
    let made = DBusConnection::for_address_sync(&address, flags, None, NONE)?;
    let named = made.call_sync(
        Some(NAME),
        PATH,
        "org.freedesktop.host.portal.Registry",
        "Register",
        Some(&(APP, VariantDict::new(None)).to_variant()),
        None,
        DBusCallFlags::NONE,
        milliseconds(SOON),
        NONE,
    );
    if let Err(error) = named {
        // 古い窓口には、名乗る方法がない。起動のしかたから見分ける。
        eprintln!("窓口にアプリの名前を伝えられませんでした: {error}");
    }
    *bus = Some(made.clone());
    Ok(made)
}

pub(crate) fn milliseconds(limit: Duration) -> i32 {
    i32::try_from(limit.as_millis()).unwrap_or(i32::MAX)
}

/// ほかと重ならない名前。
pub(crate) fn token() -> String {
    static LAST: AtomicU32 = AtomicU32::new(0);
    let number = LAST.fetch_add(1, Ordering::Relaxed);
    format!("shoclip_{}_{number}", std::process::id())
}

pub(crate) fn path(path: &str) -> Result<Variant, Refused> {
    let path = ObjectPath::try_from(path).map_err(|_| Refused::Failed(path.to_owned()))?;
    Ok(path.to_variant())
}

/// `interface` の `method` を頼み、答えが出るまで待つ。確認の窓が出ることもあるので、画面のスレッドから呼ばない。
///
/// `first` は、頼みごとの初めのほうの引数。最後の引数は、どの頼みごとでも `options` になる。
pub(crate) fn ask(
    interface: &str,
    method: &str,
    first: &[Variant],
    options: &[(&str, Variant)],
    limit: Duration,
) -> Result<VariantDict, Refused> {
    let bus = bus()?;
    let context = MainContext::new();
    let asked = context.with_thread_default(|| {
        let token = token();
        let own = bus.unique_name().unwrap_or_default();
        let own = own.trim_start_matches(':').replace('.', "_");
        let answer: Rc<RefCell<Option<(u32, VariantDict)>>> = Rc::default();
        let answered = answer.clone();
        // 頼む前に待ち始める。後からだと、答えを聞き逃すことがある。
        let _waiting = bus.subscribe_to_signal(
            Some(NAME),
            Some("org.freedesktop.portal.Request"),
            Some("Response"),
            Some(&format!("{PATH}/request/{own}/{token}")),
            None,
            DBusSignalFlags::NONE,
            move |signal| *answered.borrow_mut() = signal.parameters.get(),
        );
        let named = VariantDict::new(None);
        named.insert("handle_token", &token);
        for (name, value) in options {
            named.insert_value(name, value);
        }
        let all = first.iter().cloned().chain([named.end()]);
        bus.call_sync(
            Some(NAME),
            PATH,
            interface,
            method,
            Some(&Variant::tuple_from_iter(all)),
            None,
            DBusCallFlags::NONE,
            milliseconds(limit),
            NONE,
        )?;
        let until = Instant::now() + limit;
        // 待っている間に、時間切れにも気づけるように起きる。
        let tick = glib::timeout_source_new(
            Duration::from_millis(200),
            None,
            glib::Priority::DEFAULT,
            || glib::ControlFlow::Continue,
        );
        tick.attach(Some(&context));
        while answer.borrow().is_none() && Instant::now() < until {
            context.iteration(true);
        }
        tick.destroy();
        match answer.take() {
            Some((0, result)) => Ok(result),
            Some((1, _)) | None => Err(Refused::ByUser),
            Some((code, _)) => Err(Refused::Failed(format!("{method}: {code}"))),
        }
    });
    asked.unwrap_or_else(|error| Err(Refused::Failed(error.to_string())))
}

/// 窓口との続きもの（撮影や、キーの受け取り）を始める。
pub(crate) fn begin(interface: &str) -> Result<String, Refused> {
    let options = [("session_handle_token", token().to_variant())];
    let made = ask(interface, "CreateSession", &[], &options, SOON)?;
    let handle = made.lookup::<String>("session_handle");
    handle
        .ok()
        .flatten()
        .ok_or_else(|| Refused::Failed("CreateSession".into()))
}

/// 続きものを終える。撮影なら、画面を共有している印も消える。
///
/// 返事は待たない。ログアウトでは窓口が先に終わっていて、待つと録画の保存が間に合わない。
pub(crate) fn end(session: &str) {
    let Ok(bus) = bus() else { return };
    let interface = "org.freedesktop.portal.Session";
    let close = DBusMessage::new_method_call(Some(NAME), session, Some(interface), "Close");
    close.set_flags(DBusMessageFlags::NO_REPLY_EXPECTED | DBusMessageFlags::NO_AUTO_START);
    if let Err(error) = bus.send_message(&close, DBusSendMessageFlags::NONE) {
        eprintln!("窓口との続きものを終えられませんでした: {error}");
    }
}
