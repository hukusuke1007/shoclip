<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">エージェントのためのクリップツール</p>

<p align="center"><a href="https://shoclip.pages.dev/ja/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#入れ方"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#入れ方"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#エージェントをつなぐ"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#エージェントをつなぐ"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#エージェントをつなぐ"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#エージェントをつなぐ"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#エージェントをつなぐ"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  日本語 |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## 画面で起きていることをエージェントに見せられる

ドラッグした範囲を画像か動画にして、そのままエージェントに渡せるアプリです。MCP でつなぐと、エージェントも自分で画面を撮れます。

<p align="center"><img src="../images/story.ja.webp" width="720" alt="グラフを画像と動画で撮り、エージェントにドラッグして渡すと、エージェントがグラフを青に直し、自分で撮って確かめる"></p>

メニューバーに常駐する、macOS と Ubuntu 用の無料のデスクトップアプリです。ターミナルで使う `shoclip` コマンドもあります。アカウントの登録はなく、ShoClip が撮ったものをどこかへ送ることもありません。

- **[Mac 版をダウンロード](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)**（Apple シリコン、macOS 14 以降）
- **[Linux 版をダウンロード](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)**（Ubuntu 26.04 以降、x64）

arm64 版とほかの入れ方は、[入れ方](#入れ方)にあります。

## できること

### 撮って、そのまま渡せる

<img src="../images/paste.ja.webp" width="552" alt="撮った画像を、⌘V でエージェントの入力欄に貼る">

- ⇧⌘1 を押してドラッグすると画像、⇧⌘2 を押してドラッグすると動画が撮れます。録画は、指を離すと始まり、「停止」を押すと終わります。
- エージェントの入力欄に ⌘V で貼るか、カニからドラッグして渡します。ファイルはデスクトップにも残ります。保存先は変えられます。
- 動画を見られないエージェントには、[MCP でつないで](#エージェントをつなぐ)「今撮ったものを見て」と頼みます。画面が変わった瞬間が、画像で伝わります。
- 同じものを、Slack や GitHub の PR に貼って、人にも見せられます。

### エージェントも自分で撮れる

<img src="../images/ask.ja.webp" width="552" alt="エージェントがスクリーンショットを撮り、ずれたボタンを見つけて直す">

[MCP でつなぐ](#エージェントをつなぐ)と、作ったものが思ったとおりに見えるか、エージェントが自分で撮影・録画して確かめます。「シミュレーターを撮って、余白を確かめて」のように頼みます。録画中は赤い枠と停止ボタンが出て、自分で止められます。

### 動いた証拠を、動画で残せる

<img src="../images/proof.ja.webp" width="552" alt="ターミナルでテストが動いている間だけ ShoClip が窓を録画し、after.mp4 ができる">

エージェントの「動きました」を、自分の目で確かめられます。`shoclip` コマンドは、テストなどのコマンドを実行している間だけ録画して MP4 に残し、そのコマンドの終了コードを返します。

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

Ubuntu では、`--window` の代わりに `--region 0,0,640,720` のように範囲を指定します。

### いくつも同時に撮れる

録画しながら、次の録画を始めたり、画像を撮ったりできます。停止ボタンは録画ごとに出て、撮ったものは横に並びます。録画中に、範囲を動かしたり、大きさを変えたりすることもできます。

## エージェントをつなぐ

「設定」の「エージェント」で使うエージェントを選び、「ターミナルで実行」を押します。コマンドを自分で実行しても、同じように登録できます。

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

ほかのエージェントには、上のパスを付けた `shoclip mcp` を、stdio のサーバーとして登録します。

エージェントからの撮影は、初めはオンです。オンの間は、同じパソコンで動くほかのプログラムも、ShoClip を通して画面を撮れます。「設定」の「エージェント」でオフにできます。

## 入れ方

### macOS

Apple シリコンの Mac と、macOS 14 以降が必要です。[ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg) をダウンロードして開き、ShoClip を「アプリケーション」に移します。初めて撮るときに、macOS が画面収録の許可を求めます。

`shoclip` コマンドも使うなら、リンクを作ります。

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

Ubuntu 26.04 以降の、標準のデスクトップが必要です。[x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) か [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) のパッケージをダウンロードして、apt で入れます。`shoclip` コマンドも一緒に入ります。

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### コマンドで入れる

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

macOS でも Ubuntu でも、次の1行でアプリと `shoclip` コマンドが入ります。もう一度実行すると、新しい版になります。

新しい版が出ると、ShoClip が自動で見つけます。更新は、ShoClip のメニューから行います。

### 自分でビルドする

[Rust](https://rustup.rs)、[Node.js](https://nodejs.org) 24、[pnpm](https://pnpm.io) が必要です。Mac では、Xcode のコマンドラインツールも使います。

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## ショートカット

| | Mac | Ubuntu |
| --- | --- | --- |
| 画像を撮る | ⇧⌘1 | Ctrl+Shift+1 |
| 動画を撮る | ⇧⌘2 | Ctrl+Shift+2 |
| 範囲の選択を取り消す | Esc | Esc |
| 撮ったものを閉じる | Esc | Esc |
| 撮った動画を再生、一時停止する | Space | Space |
| 撮ったものをゴミ箱に入れる | ⇧⌘⌫ | ボタンを使う |

Ubuntu の Esc とスペースは、撮ったものにマウスを載せてから押します。ショートカットは設定で変えられます。詳しい使い方は[ガイド](../GUIDE.ja.md)にあります。

## プライバシー

撮ったものと設定は、お使いのパソコンに残ります。ShoClip が通信するのは、更新のためだけです。起動したときと1時間ごとに、新しい版があるかを GitHub に確かめ、頼まれたときに受け取ります。自動の確認は、設定でオフにできます。エージェントに渡したものは、そのエージェントが使う AI のサービスに送られます。詳しくは[プライバシーポリシー](https://shoclip.pages.dev/ja/privacy)をご覧ください。

## できないこと

- 音声とカメラの記録、編集はできません。
- GIF は1分で止まります。設定で10分まで延ばせます。MP4 は、初めは制限がありません。
- Ubuntu 版の動画は MP4（VP9）だけです。X のように H.264 を求めるサービスには、変換してから投稿してください。
- Ubuntu 版では、エージェントと `shoclip` コマンドから撮れるのは画面とその一部だけで、窓は指定できません。
- Ubuntu 版は、arm64 の仮想マシンで確かめました。x64 のパソコンでは、まだ確かめていません。

## 開発に参加する

準備、検査、設計の文書は、[CONTRIBUTING.md](../../CONTRIBUTING.md) にまとめています。

## ライセンス

[MIT](../../LICENSE) です。使っているライブラリのライセンスは、アプリの「設定」の「アプリについて」で見られます。

ShoClip は非公式のプロジェクトで、Anthropic、OpenAI、Google、xAI、OpenCode とは関係がありません。製品名とロゴは、それぞれの権利者のものです。
