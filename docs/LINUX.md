# Linux への対応方針

まだ実装していない。2026-12-30 に調べて決めたことを残す。始めるときは、下の「先に確かめること」から進める。

## 決めたこと

- 動画の形式は MP4 だけにする。GIF は出さない。設定の「動画」にも、形式の選択を出さない。
- 今は方針の記録だけにして、実装は始めない。

画像の形式（PNG、JPEG）は macOS と同じにする想定で、まだ決めていない。

## 前提

Ubuntu の標準のデスクトップ（GNOME）は、[GNOME 50 で X11 のセッションがなくなり](https://www.ghacks.net/2026/03/20/gnome-50-releases-with-x11-session-support-removed-and-wayland/)、Wayland だけになった。そのため Wayland を対象にし、画面の撮影やショートカットは xdg-desktop-portal を通して頼む。

## 方式の案

「根拠」が「見立て」のものは、まだ試していない。

| 項目 | 案 | 根拠 |
| --- | --- | --- |
| ショートカット | portal の GlobalShortcuts | [GNOME 48 から使える](https://release.gnome.org/48/developers/)。KDE は、対応した版を確かめていない |
| 撮影 | portal の ScreenCast と PipeWire で画面全体を受け取り、選んだ範囲を自分で切り抜く | 見立て |
| 撮影の許可 | 初回に OS の確認が出る。2回目からは、覚えておいた合言葉（`restore_token`）で省く | [GNOME 42 から使える](https://gitlab.gnome.org/GNOME/xdg-desktop-portal-gnome/-/merge_requests/88) |
| 範囲の選択 | 画面いっぱいの窓に、撮ったばかりの画面を出して選んでもらう | 見立て。GNOME には、ほかの窓の上に重ねるための仕組み（layer-shell）がないとされる |
| 停止 | トレイだけにする。ショートカットは次の録画を始める | 見立て。自分の窓を撮影から外せず、枠や停止ボタンが動画に映るおそれがある |
| クリップボード | ファイルの場所（`text/uri-list`）を入れる | 見立て |
| MP4 | 下の「MP4 の手段」 | |

macOS と同じく、止めたらそのまま貼れることを優先する。

## MP4 の手段

H.264 には特許料の扱いがある。

| 手段 | 判断 |
| --- | --- |
| Cisco が配る OpenH264 のバイナリ | **第一候補。** 特許料は Cisco が持つ。ただし、[利用者の PC に、本体とは別にダウンロードすることが条件](https://scancode-licensedb.aboutcode.org/cisco-avch264-patent.html)で、同梱はできない。Cisco の提供だという表示も要る |
| OpenH264 を自分でビルドして同梱 | 不採用。特許料を自分で払うことになる |
| x264 | 不採用。GPL なので、MIT のまま同梱できない |
| PC に入っている GStreamer やハードウェアの変換 | 未調査。使えれば、ダウンロードが要らない |

OpenH264 を使うと、初回にダウンロードが起きる。「通信をしない」と決めた[設計の「安全」](DESIGN.md#安全)を見直し、README の説明も変える。

## コードの分け方

- そのまま使える: `shoclip-core`、`shoclip-service`、設定の窓（React）、`locales/`。
- 作り直す: `shoclip-mac` に当たる部分（撮影、書き出し、重ねて出す画面、クリップボード）。`shoclip-linux` として分ける。
- 直す: `apps/desktop/src-tauri` は、`shoclip-mac` と AppKit を直接呼んでいる。OS ごとに差し替えられる形にする。文にも macOS や Finder の名前が入っている。

## 公式サイト

`apps/lp` は、今は「Linux 版は準備中」と出している。配り始めるときに、次を直す。

- `src/site.ts` の `linux` に、受け取る URL を入れる。「準備中」が消えて、ダウンロードのボタンが出る。
- `src/copy/` の `note`（対応する OS）、`pasteText`（⇧⌘6、⇧⌘7、⌘V）、`a3`（GIF）は、macOS のことだけを書いている。
- `src/parts/agents.tsx` の登録のコマンドは、`/Applications` の中を指している。
- プライバシーポリシー（`src/pages/privacy.*.md`）の保存場所。OpenH264 を後からダウンロードするなら、「外部と通信するとき」にも書く。

## 先に確かめること

1. Ubuntu の GNOME で「範囲を選び、MP4 で撮り、貼る」だけの試作を作る。
2. 2回目から許可の確認が出ないか、選んだ範囲と撮れた範囲がずれないか、Slack、ブラウザー、ターミナルに貼れるかを見る。
3. MP4 の手段を決める。

開発に使っている Mac のほかに、Linux の実機が要る。コンテナの中では、操作感や許可の画面を確かめられない。
