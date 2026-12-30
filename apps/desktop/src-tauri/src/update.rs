//! アプリ自身の更新。配布元と公開鍵は tauri.conf.json の `plugins.updater`、決まりは
//! `shoclip-service` の `update.rs` に書く。

use std::io::ErrorKind;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use shoclip_service::{Failure, Offer, Service};
use tauri::async_runtime::block_on;
use tauri::utils::platform::bundle_type;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::control::{Signal, post};
use crate::os::desktop;
use crate::{system, tray, windows};

/// 自動で調べる間隔。何日も開いたままでも、その日のうちに気づけるようにする。
const EVERY: Duration = Duration::from_secs(60 * 60);
/// 返事がないときに、あきらめるまでの時間。遅い回線でも受け取り続けられるように、全体の上限はない。
const CONNECT: Duration = Duration::from_secs(15);
const READ: Duration = Duration::from_secs(30);

struct Found(Update);

impl Offer for Found {
    fn version(&self) -> &str {
        &self.0.version
    }

    fn install(&self) -> Result<(), Failure> {
        let archive = block_on(self.0.download(|_, _| (), || ()));
        archive
            .and_then(|archive| desktop::install(&self.0, &archive))
            .map_err(|error| {
                eprintln!("更新できませんでした: {error}");
                match error {
                    Error::TempDirNotOnSameMountPoint => Failure::Misplaced,
                    Error::Io(error) if error.kind() == ErrorKind::ReadOnlyFilesystem => {
                        Failure::Misplaced
                    }
                    _ => Failure::UpdateFailed,
                }
            })
    }
}

pub fn is_supported() -> bool {
    !tauri::is_dev() && !system::is_driven() && bundle_type().is_some()
}

pub fn find(app: &AppHandle) -> Result<Option<Arc<dyn Offer>>, Failure> {
    let updater = app
        .updater_builder()
        .configure_client(|client| client.connect_timeout(CONNECT).read_timeout(READ))
        .build();
    match updater.and_then(|updater| block_on(updater.check())) {
        Ok(found) => Ok(found.map(|update| Arc::new(Found(update)) as Arc<dyn Offer>)),
        Err(error) => {
            eprintln!("新しい版を調べられませんでした: {error}");
            Err(Failure::CheckFailed)
        }
    }
}

/// 起動したときと、1時間ごとに調べる。
pub fn keep_checking(service: Arc<Service>) {
    thread::spawn(move || {
        loop {
            service.check_update_quietly();
            if service.offer().is_some() {
                tray::refresh();
            }
            thread::sleep(EVERY);
        }
    });
}

/// メニューから頼まれた更新。できなければ、設定の窓で理由を見せる。
pub fn install(app: &AppHandle) {
    let service = app.state::<Arc<Service>>().inner().clone();
    thread::spawn(move || {
        if service.install_update().is_err() {
            post(Signal::Show(windows::show_general));
        }
    });
}
