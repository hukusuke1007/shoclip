# 開発の手順

## 準備

Rust（`Cargo.toml` の `rust-version` 以上）、Node.js 24、pnpm、Xcode のコマンドラインツールが必要です。

```sh
pnpm install
pnpm --filter desktop exec playwright install webkit    # E2E テスト用。1回だけ
pnpm dev
```

`pnpm dev` は 1430 と 1431、公式サイトの `pnpm lp` は 1432 のポートを使います。画面収録の許可は、起動したターミナルに対して求められます。

Linux 版は、Ubuntu 26.04 以降で作って動かします。Xcode の代わりに `scripts/ci-linux.sh` で要るものを入れます。Mac で開発しているなら、仮想マシンを使えます。手順は [Linux 版の「確かめ方」](docs/LINUX.md#確かめ方)にあります。

## 検査

| コマンド | 内容 |
| --- | --- |
| `pnpm check` | 整形、lint、型、clippy、Rust のテスト、アプリと公式サイトの E2E テスト。変更を渡す前に必ず通す |
| `pnpm --filter desktop libraries` | 「アプリについて」に出す、ライブラリのライセンスの一覧を作り直す。依存を変えたら動かす |
| `pnpm specs` | `specs/` の TLA+ の仕様。Java が要る。`session.rs` を変えたら動かす |
| `pnpm deny`、`pnpm audit` | 依存の脆弱性とライセンス |
| `pnpm run app` | 手元で使う `.app` を作り、動いているものと入れ替える。Developer ID の証明書があれば署名し、画面収録の許可を保つ |
| `pnpm --filter lp og` | 公式サイトを SNS に貼ったときの画像を作り直す。使い方の絵か見出しを変えたら動かす |
| `pnpm --filter lp readme` | README に載せる動く絵（`docs/images`）を、公式サイトの絵から作り直す。`img2webp` が要る（`brew install webp`）。2分ほどかかる |
| `pnpm --filter desktop icons` | SVG からアイコンを作り直す |
| `scripts/test-install.sh` | `install.sh` を、偽の配布元と一時フォルダで試す。`pnpm check` にも入っている |
| `pnpm dist`、`pnpm release` | 配るファイルを作る、版を付けて出す。[配布の手順](docs/RELEASE.md) |
| `scripts/dist-linux.sh` | Ubuntu で、配る `.deb` を作る |

プッシュの前に、手元で `pnpm check` を通してください。CI は、プッシュで変えたファイルによって自動で動きます。

| 変えたもの | 動くもの |
| --- | --- |
| アプリの画面と文（`apps/desktop`、`locales`） | CI と LP。公式サイトの絵と文も、ここから取り込むため |
| 公式サイト（`apps/lp`） | LP だけ |
| `docs/` と、一番上のフォルダの `.md` | 動かない |
| そのほか（`crates`、`scripts` など） | CI だけ |

手で動かすときは、`gh workflow run CI` か `gh workflow run LP` を使います。

`pnpm check` は、動かしている OS のコードだけを調べます。共通のコードか `shoclip-linux` を変えたら、Ubuntu でも `cargo clippy --workspace --all-targets -- -D warnings` と `cargo test --workspace` を通してください。

E2E テストは、設定と許可の窓を、偽の OS をつないだ本物の `Service` で動かします。`shoclip` コマンドは、偽の ShoClip につないで動かします（`crates/shoclip-e2e/tests/cli.rs`）。録画は本物の画面が要るので、[設計の「確かめ方」](docs/DESIGN.md#確かめ方)の手順で確かめます。

## 決まり

- 判断は `shoclip-core` に書き、テストを付ける。macOS に触るコードは `shoclip-mac`、Linux に触るコードは `shoclip-linux` に閉じる。片方だけに機能を足したら、もう片方では「できない」と答える同じ名前のものを置く。
- React の effect は `src/effects/` の中だけで使う。
- 画面に出す文は `locales/` に置き、9つの言語をすべて揃える。Linux で言い方が変わる文は、`locales/linux/` にも置く。README を変えたら、ほかの8言語（`docs/readme/`）も揃える。細かい使い方は `docs/GUIDE.md` と `docs/GUIDE.ja.md` に書く。公式サイトの文は `apps/lp/src/copy/` にあり、機能を変えたら見直す。
- コメントには、コードから読めない理由だけを書く。検査をコメントで止めない。
- 録画の試し撮りには自分の画面が映る。リポジトリや Issue に入れない。
