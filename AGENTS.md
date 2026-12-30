# ShoClip

macOS のメニューバーと Ubuntu の上のバーに常駐する範囲録画ツール。Tauri v2 + Rust + React。

- 迷ったら「ドラッグし終えたら録画が始まり、止めたらそのまま貼れる」を優先する。範囲と上限は [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md)。
- 構成と、方式を選んだ理由は [docs/DESIGN.md](docs/DESIGN.md)。Linux での違いは [docs/LINUX.md](docs/LINUX.md)。手順と検査は [CONTRIBUTING.md](CONTRIBUTING.md)。
- 変更したら `pnpm check` を通す。`crates/shoclip-core/src/session.rs` を変えたら `specs/Recording.tla` も直し、`pnpm specs` を通す。
- 本物の画面で確かめるときは、使っている人の手前に窓を出さない。[確かめ方](docs/DESIGN.md#確かめ方)の `drive` を使う。撮った動画は、確かめたら消す。
- 性能に関わる所を変えたら測り直し、[docs/PROGRESS.md](docs/PROGRESS.md) の値を直す。
