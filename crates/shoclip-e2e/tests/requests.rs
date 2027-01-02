//! 窓からの頼みごとを、画面を使わずに確かめる。

use std::fs;
use std::process::Command;

use serde_json::{Value, json};
use shoclip_core::session::Kind;
use shoclip_core::settings::Appearance;
use shoclip_e2e::{Fake, usual};
use shoclip_service::{Failure, Refusal, Service};

fn ask(service: &Service, request: Value) -> Result<Value, Refusal> {
    service.handle(serde_json::from_value(request).unwrap())
}

/// 今の設定。登録用のコマンドは長いので、画面のテストで確かめる。
fn settings(service: &Service) -> Value {
    let mut now = ask(service, json!({"type": "settings"})).unwrap();
    now.as_object_mut().unwrap().remove("commands").unwrap();
    now
}

fn keys(key: &str) -> Value {
    json!({"type": "set-shortcut", "kind": "video", "shortcut": {
        "control": cfg!(target_os = "linux"), "option": false, "shift": true,
        "command": !cfg!(target_os = "linux"), "key": key
    }})
}

#[test]
fn the_first_settings_are_the_ones_we_promised() {
    let root = tempfile::tempdir().unwrap();
    let service = Fake::new(root.path()).unwrap().service().unwrap();

    assert_eq!(
        settings(&service),
        json!({
            "format": "mp4", "rate": 30, "rates": [15, 30, 60], "imageFormat": "png",
            "minutes": null, "lengths": [1, 5, 10, 30, 60, null],
            "folder": "desktop", "folderName": "Desktop",
            "imageFolder": "desktop", "imageFolderName": "Desktop",
            "shortcut": usual("2"), "hasShortcut": true,
            "imageShortcut": usual("1"), "hasImageShortcut": true,
            "trashShortcut": usual("⌫"), "hasTrashShortcut": true,
            "changedShortcuts": [], "systemUsesKeys": true, "playsSound": true, "playsVideoSound": true, "opensAtLogin": false,
            "closesAfter": 10, "closings": [5, 10, 20, 30, 60, null],
            "language": null, "shownLanguage": "en", "appearance": null,
            "checksUpdates": true, "allowsAgents": true,
            "version": "0.1.0",
        })
    );
}

#[test]
fn settings_survive_a_restart() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    fake.state().picked = Some(root.path().join("clips"));
    let service = fake.service().unwrap();
    for request in [
        json!({"type": "set-format", "format": "gif"}),
        json!({"type": "set-rate", "rate": 10}),
        json!({"type": "set-minutes", "minutes": 3}),
        json!({"type": "set-image-format", "format": "jpeg"}),
        json!({"type": "pick-folder", "kind": "video"}),
        json!({"type": "set-folder", "kind": "image", "folder": "downloads"}),
        keys("KeyR"),
        json!({"type": "set-shortcut", "kind": "trash", "shortcut": {
            "control": true, "option": false, "shift": false, "command": true, "key": "KeyX"
        }}),
        json!({"type": "set-sound", "kind": "image", "plays": false}),
        json!({"type": "set-sound", "kind": "video", "plays": false}),
        json!({"type": "set-closing", "seconds": null}),
        json!({"type": "set-login", "opens": true}),
        json!({"type": "set-language", "language": "zh-Hant"}),
        json!({"type": "set-appearance", "appearance": "dark"}),
        json!({"type": "set-check-updates", "checks": false}),
        json!({"type": "set-agents", "allows": false}),
    ] {
        ask(&service, request).unwrap();
    }
    let after = settings(&fake.service().unwrap());

    let other = if cfg!(target_os = "linux") {
        "Ctrl+Super+X"
    } else {
        "⌃⌘X"
    };
    assert_eq!(
        after,
        json!({
            "format": "gif", "rate": 10, "rates": [10, 20], "imageFormat": "jpeg",
            "minutes": 3, "lengths": [1, 3, 5, 10],
            "folder": "other", "folderName": root.path().join("clips"),
            "imageFolder": "downloads", "imageFolderName": "下載項目",
            "shortcut": usual("R"), "hasShortcut": true,
            "imageShortcut": usual("1"), "hasImageShortcut": true,
            "trashShortcut": other, "hasTrashShortcut": true,
            "changedShortcuts": ["video", "trash"], "systemUsesKeys": true, "playsSound": false, "playsVideoSound": false, "opensAtLogin": true,
            "closesAfter": null, "closings": [5, 10, 20, 30, 60, null],
            "language": "zh-Hant", "shownLanguage": "zh-Hant", "appearance": "dark",
            "checksUpdates": false, "allowsAgents": false,
            "version": "0.1.0",
        })
    );
    assert_eq!(
        fake.state().shortcuts,
        [usual("R"), usual("1"), other.into()]
    );
}

#[test]
fn the_appearance_is_used_at_once_and_after_a_restart() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    assert_eq!(fake.state().appearance, None);
    ask(
        &service,
        json!({"type": "set-appearance", "appearance": "light"}),
    )
    .unwrap();
    assert_eq!(fake.state().appearance, Some(Appearance::Light));

    fake.state().appearance = None;
    let service = fake.service().unwrap();
    assert_eq!(fake.state().appearance, Some(Appearance::Light));
    ask(
        &service,
        json!({"type": "set-appearance", "appearance": null}),
    )
    .unwrap();
    assert_eq!(fake.state().appearance, None);
}

#[test]
fn opening_at_login_is_turned_on_only_once() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    service.open_at_login_first();
    assert!(fake.state().opens_at_login);

    ask(&service, json!({"type": "set-login", "opens": false})).unwrap();
    fake.service().unwrap().open_at_login_first();
    assert!(!fake.state().opens_at_login);
}

/// 断られたキーに替えて、録画を始められなくなることを防ぐ。
#[test]
fn a_refused_key_leaves_the_old_one_working() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    fake.state().taken.insert(usual("R"));
    let service = fake.service().unwrap();
    for (key, answer) in [
        (
            "KeyR",
            json!({"reason": "not-registered", "tried": usual("R")}),
        ),
        (
            "Digit5",
            json!({"reason": "used-by-system", "tried": usual("5")}),
        ),
        (
            "Digit1",
            json!({"reason": "used-by-other", "tried": usual("1")}),
        ),
        (
            "Backspace",
            json!({"reason": "used-by-other", "tried": usual("⌫")}),
        ),
        ("Escape", json!({"reason": "unknown-key"})),
    ] {
        ask(&service, json!({"type": "wait-for-keys", "waits": true})).unwrap();
        assert!(fake.state().shortcuts.is_empty());
        let refusal = ask(&service, keys(key)).unwrap_err();

        assert_eq!(serde_json::to_value(refusal).unwrap(), answer);
        assert_eq!(fake.state().shortcuts, [usual("2"), usual("1"), usual("⌫")]);
    }
}

/// macOS 側で切ってあれば、⇧⌘4 も使える。開き直しても、初めのキーに戻さない。
#[test]
fn a_key_macos_gave_up_can_be_used() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    fake.state().system_keys.remove(&usual("4"));
    let service = fake.service().unwrap();

    ask(&service, keys("Digit4")).unwrap();
    let after = settings(&fake.service().unwrap());

    assert_eq!(after["shortcut"], usual("4"));
    assert_eq!(after["systemUsesKeys"], false);
    assert_eq!(fake.state().shortcuts, [usual("4"), usual("1"), usual("⌫")]);
}

#[test]
fn a_setting_that_cannot_be_saved_is_not_changed() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    // 書き込み先の名前をフォルダでふさぐ。
    fs::create_dir_all(root.path().join("config/settings.json/x")).unwrap();
    let refusal = ask(&service, json!({"type": "set-format", "format": "gif"})).unwrap_err();
    let refused_key = ask(&service, keys("KeyR")).unwrap_err();

    assert_eq!(json!(refusal), json!({"reason": "not-saved"}));
    assert_eq!(
        json!(refused_key),
        json!({"reason": "not-saved", "tried": usual("R")})
    );
    let now = ask(&service, json!({"type": "settings"})).unwrap();
    assert_eq!(
        (&now["format"], &now["shortcut"]),
        (&json!("mp4"), &json!(usual("2")))
    );
    assert_eq!(fake.state().shortcuts, [usual("2"), usual("1"), usual("⌫")]);
}

#[test]
fn picking_the_desktop_is_the_same_as_choosing_it() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    fake.state().picked = Some(root.path().join("movies"));
    let view = ask(
        &fake.service().unwrap(),
        json!({"type": "pick-folder", "kind": "image"}),
    )
    .unwrap();

    assert_eq!(
        (&view["folder"], &view["imageFolder"]),
        (&json!("desktop"), &json!("movies"))
    );
}

#[test]
fn the_page_cannot_name_a_path_or_a_strange_rate() {
    let root = tempfile::tempdir().unwrap();
    let service = Fake::new(root.path()).unwrap().service().unwrap();
    for request in [
        json!({"type": "set-folder", "kind": "video", "folder": "/etc"}),
        json!({"type": "set-folder", "kind": "video", "folder": {"other": "/etc"}}),
        // 選ぶのは macOS の画面で、頼む側は場所を書けない。
        json!({"type": "pick-folder", "kind": "video", "folder": "/etc"}),
        json!({"type": "run"}),
    ] {
        assert!(serde_json::from_value::<shoclip_service::Request>(request).is_err());
    }
    let refusal = ask(&service, json!({"type": "set-rate", "rate": 1000})).unwrap_err();
    assert_eq!(json!(refusal), json!({"reason": "not-allowed"}));
    let refusal = ask(&service, json!({"type": "set-closing", "seconds": 0})).unwrap_err();
    assert_eq!(json!(refusal), json!({"reason": "not-allowed"}));

    ask(&service, json!({"type": "set-format", "format": "gif"})).unwrap();
    let refusal = ask(&service, json!({"type": "set-minutes", "minutes": null})).unwrap_err();
    assert_eq!(json!(refusal), json!({"reason": "not-allowed"}));
}

#[test]
fn the_last_clip_is_forgotten_when_it_is_gone() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    let recording = service.files().recording(1, "mp4");
    fs::write(&recording, "録画").unwrap();
    let clip = service
        .place(&recording, service.settings().folder(Kind::Video), "clip")
        .unwrap();

    assert_eq!(clip, root.path().join("desktop/clip.mp4"));
    assert_eq!(fake.service().unwrap().last(), Some(clip.clone()));
    fs::remove_file(clip).unwrap();
    assert_eq!(service.look(), None);
    assert_eq!(service.last(), None);
}

/// `shoclip folders` と、MCP の `get_save_folders` の答え。
#[test]
fn the_folders_are_paths_that_follow_the_settings() {
    let root = tempfile::tempdir().unwrap();
    let service = Fake::new(root.path()).unwrap().service().unwrap();
    let place = |name| json!({"path": root.path().join(name), "exists": true});
    let captures = json!({"path": root.path().join("cache/frames"), "kept_days": 7});
    assert_eq!(
        service.folders(),
        json!({"images": place("desktop"), "videos": place("desktop"), "captures": captures})
    );

    let request = json!({"type": "set-folder", "kind": "image", "folder": "movies"});
    ask(&service, request).unwrap();
    assert_eq!(service.folders()["images"], place("movies"));

    // 外付けのディスクを外したときなど。
    fs::remove_dir(root.path().join("desktop")).unwrap();
    let gone = json!({"path": root.path().join("desktop"), "exists": false});
    assert_eq!(service.folders()["videos"], gone);
}

#[test]
fn a_clip_can_go_elsewhere_when_the_folder_is_gone() {
    let root = tempfile::tempdir().unwrap();
    let service = Fake::new(root.path()).unwrap().service().unwrap();
    fs::remove_dir(root.path().join("desktop")).unwrap();
    let recording = service.files().recording(1, "mp4");
    fs::write(&recording, "録画").unwrap();

    assert!(
        service
            .place(&recording, service.settings().folder(Kind::Video), "clip")
            .is_err()
    );
    let clip = service
        .place_in(&recording, &root.path().join("clips"), "clip")
        .unwrap();
    assert_eq!(fs::read_to_string(clip).unwrap(), "録画");
}

#[test]
fn each_shortcut_is_changed_on_its_own() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    let mut request = keys("KeyS");
    request["kind"] = json!("image");
    let view = ask(&service, request).unwrap();

    assert_eq!(
        (&view["shortcut"], &view["imageShortcut"]),
        (&json!(usual("2")), &json!(usual("S")))
    );
    assert_eq!(fake.state().shortcuts, [usual("2"), usual("S"), usual("⌫")]);
}

#[test]
fn an_update_is_found_and_put_in_place_once() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    let update = |request: &str| ask(&service, json!({"type": request})).unwrap();

    assert_eq!(update("check-update")["isLatest"], true);
    fake.state().offer = Some("0.2.0".into());
    let found = update("check-update");
    assert_eq!(
        (&found["offer"], &found["isLatest"]),
        (&json!("0.2.0"), &json!(false))
    );

    // 録画中に入れ替えると、開き直すときに録画を失う。
    fake.state().is_busy = true;
    assert_eq!(update("install-update")["failure"], "busy");
    assert!(fake.state().installed.is_empty());
    assert_eq!(fake.state().reopened, 0);

    fake.state().is_busy = false;
    let done = update("install-update");
    assert_eq!(
        (&done["phase"], &done["failure"]),
        (&json!("installing"), &Value::Null)
    );
    update("install-update");
    assert_eq!(fake.state().installed, ["0.2.0"]);
    assert_eq!(fake.state().reopened, 1);
}

#[test]
fn a_failed_update_can_be_tried_again() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    fake.state().offer = Some("0.2.0".into());
    fake.state().refuses_update = Some(Failure::Misplaced);
    ask(&service, json!({"type": "check-update"})).unwrap();

    let failed = ask(&service, json!({"type": "install-update"})).unwrap();
    assert_eq!(
        (&failed["failure"], &failed["offer"]),
        (&json!("misplaced"), &json!("0.2.0"))
    );

    fake.state().refuses_update = None;
    assert_eq!(service.install_update(), Ok(()));
    assert_eq!(fake.state().installed, ["0.2.0"]);
}

/// 自動の確認は、設定がオフなら通信せず、つながらなくても何も言わない。
#[test]
fn the_quiet_check_stays_quiet() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    fake.state().is_offline = true;
    service.check_update_quietly();
    assert_eq!(
        ask(&service, json!({"type": "update"})).unwrap()["failure"],
        Value::Null
    );
    let asked = ask(&service, json!({"type": "check-update"})).unwrap();
    assert_eq!(asked["failure"], "check-failed");

    fake.state().is_offline = false;
    fake.state().offer = Some("0.2.0".into());
    ask(
        &service,
        json!({"type": "set-check-updates", "checks": false}),
    )
    .unwrap();
    service.check_update_quietly();
    assert_eq!(service.offer(), None);
    ask(
        &service,
        json!({"type": "set-check-updates", "checks": true}),
    )
    .unwrap();
    service.check_update_quietly();
    assert_eq!(service.offer().as_deref(), Some("0.2.0"));
}

/// 登録用のコマンドは、どのフォルダで実行するかまで決めて、ターミナルに渡す。
#[test]
fn a_command_runs_where_it_should() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    let run = |agent: &str, scope: &str| {
        let request = json!({"type": "run-command", "agent": agent, "scope": scope});
        ask(&service, request).map_err(|refusal| refusal.reason)
    };
    let program = "'/Applications/ShoClip.app/Contents/MacOS/shoclip' mcp";

    run("claude", "user").unwrap();
    let ran = fake.state().ran.pop().unwrap();
    assert!(ran.starts_with("cd ~ || exit\n"));
    let command = format!("\nclaude mcp add --scope user shoclip -- {program}\n");
    assert!(ran.ends_with(&command), "{ran}");

    // フォルダを選ぶのをやめた。
    run("claude", "project").unwrap();
    assert!(fake.state().ran.is_empty());

    fake.state().picked = Some("/tmp/it's $HOME".into());
    run("open-code", "project").unwrap();
    let ran = fake.state().ran.pop().unwrap();
    assert!(
        ran.starts_with("cd '/tmp/it'\\''s $HOME' || exit\n"),
        "{ran}"
    );
    assert!(ran.ends_with(&format!("\nopencode mcp add shoclip -- {program}\n")));

    fake.state().refuses_terminal = true;
    assert_eq!(run("codex", "user"), Err(Failure::NotRun));
    assert!(fake.state().ran.is_empty());
}

/// agy のプロジェクトの設定には、前からある登録を残して書き足す。
#[test]
fn agy_keeps_what_the_project_already_had() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    let service = fake.service().unwrap();
    let project = root.path().join("it's a project");
    let file = project.join(".agents/mcp_config.json");
    fs::create_dir(&project).unwrap();
    let register = || {
        fake.state().picked = Some(project.clone());
        let request = json!({"type": "run-command", "agent": "agy", "scope": "project"});
        ask(&service, request).unwrap();
        let script = fake.state().ran.pop().unwrap();
        let done = Command::new("sh").args(["-c", &script]).output().unwrap();
        let written = serde_json::from_slice::<Value>(&fs::read(&file).unwrap());
        (done.status.success(), written.ok())
    };
    let program = "/Applications/ShoClip.app/Contents/MacOS/shoclip";
    let shoclip = json!({"command": program, "args": ["mcp"]});

    let fresh = json!({"mcpServers": {"shoclip": shoclip}});
    assert_eq!(register(), (true, Some(fresh.clone())));
    assert_eq!(register(), (true, Some(fresh)));

    let other = json!({"url": "https://example.com/mcp"});
    let before = json!({"mcpServers": {"other": other}});
    fs::write(&file, before.to_string()).unwrap();
    let both = json!({"mcpServers": {"other": other, "shoclip": shoclip}});
    assert_eq!(register(), (true, Some(both)));

    // 読めない設定は、書き換えない。
    fs::write(&file, "broken {").unwrap();
    assert_eq!(register(), (false, None));
    assert_eq!(fs::read_to_string(&file).unwrap(), "broken {");
}
