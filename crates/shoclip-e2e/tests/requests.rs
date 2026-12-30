//! 窓からの頼みごとを、画面を使わずに確かめる。

use std::fs;

use serde_json::{Value, json};
use shoclip_core::session::Kind;
use shoclip_e2e::Fake;
use shoclip_service::{Refusal, Service};

fn ask(service: &Service, request: Value) -> Result<Value, Refusal> {
    service.handle(serde_json::from_value(request).unwrap())
}

fn keys(key: &str) -> Value {
    json!({"type": "set-shortcut", "kind": "video", "shortcut": {
        "control": false, "option": false, "shift": true, "command": true, "key": key
    }})
}

#[test]
fn the_first_settings_are_the_ones_we_promised() {
    let root = tempfile::tempdir().unwrap();
    let service = Fake::new(root.path()).unwrap().service().unwrap();

    assert_eq!(
        ask(&service, json!({"type": "settings"})).unwrap(),
        json!({
            "format": "mp4", "rate": 30, "rates": [15, 30, 60], "imageFormat": "png",
            "folder": "desktop", "folderName": "Desktop",
            "imageFolder": "desktop", "imageFolderName": "Desktop",
            "shortcut": "⇧⌘6", "hasShortcut": true,
            "imageShortcut": "⇧⌘7", "hasImageShortcut": true, "opensAtLogin": false,
            "language": null, "shownLanguage": "en",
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
        json!({"type": "set-image-format", "format": "jpeg"}),
        json!({"type": "pick-folder", "kind": "video"}),
        json!({"type": "set-folder", "kind": "image", "folder": "downloads"}),
        keys("KeyR"),
        json!({"type": "set-login", "opens": true}),
        json!({"type": "set-language", "language": "zh-Hant"}),
    ] {
        ask(&service, request).unwrap();
    }
    let after = ask(&fake.service().unwrap(), json!({"type": "settings"})).unwrap();

    assert_eq!(
        after,
        json!({
            "format": "gif", "rate": 10, "rates": [10, 20], "imageFormat": "jpeg",
            "folder": "other", "folderName": "clips",
            "imageFolder": "downloads", "imageFolderName": "下載項目",
            "shortcut": "⇧⌘R", "hasShortcut": true,
            "imageShortcut": "⇧⌘7", "hasImageShortcut": true, "opensAtLogin": true,
            "language": "zh-Hant", "shownLanguage": "zh-Hant",
        })
    );
    assert_eq!(fake.state().shortcuts, ["⇧⌘R", "⇧⌘7"]);
}

/// 断られたキーに替えて、録画を始められなくなることを防ぐ。
#[test]
fn a_refused_key_leaves_the_old_one_working() {
    let root = tempfile::tempdir().unwrap();
    let fake = Fake::new(root.path()).unwrap();
    fake.state().taken.insert("⇧⌘R".into());
    let service = fake.service().unwrap();
    for (key, answer) in [
        ("KeyR", json!({"reason": "not-registered", "tried": "⇧⌘R"})),
        (
            "Digit5",
            json!({"reason": "used-by-system", "tried": "⇧⌘5"}),
        ),
        ("Digit7", json!({"reason": "used-by-other", "tried": "⇧⌘7"})),
        ("Escape", json!({"reason": "unknown-key"})),
    ] {
        ask(&service, json!({"type": "wait-for-keys", "waits": true})).unwrap();
        assert!(fake.state().shortcuts.is_empty());
        let refusal = ask(&service, keys(key)).unwrap_err();

        assert_eq!(serde_json::to_value(refusal).unwrap(), answer);
        assert_eq!(fake.state().shortcuts, ["⇧⌘6", "⇧⌘7"]);
    }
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
        json!({"reason": "not-saved", "tried": "⇧⌘R"})
    );
    let now = ask(&service, json!({"type": "settings"})).unwrap();
    assert_eq!(
        (&now["format"], &now["shortcut"]),
        (&json!("mp4"), &json!("⇧⌘6"))
    );
    assert_eq!(fake.state().shortcuts, ["⇧⌘6", "⇧⌘7"]);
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
        (&json!("⇧⌘6"), &json!("⇧⌘S"))
    );
    assert_eq!(fake.state().shortcuts, ["⇧⌘6", "⇧⌘S"]);
}
