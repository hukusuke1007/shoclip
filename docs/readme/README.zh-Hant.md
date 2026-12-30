<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">為 AI 代理打造的擷取工具</p>

<p align="center"><a href="https://shoclip.pages.dev/zh-hant/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#安裝"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#安裝"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#連接-ai-代理"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#連接-ai-代理"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#連接-ai-代理"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#連接-ai-代理"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#連接-ai-代理"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  繁體中文 |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## 讓 AI 代理看到你螢幕上的情況

在螢幕上拖移選取區域，擷取成影像或錄成影片，直接交給 AI 代理。透過 MCP 連接後，AI 代理也能自行擷取螢幕。

<p align="center"><img src="../images/story.zh-Hant.webp" width="720" alt="把圖表擷取成影像並錄成影片，拖給 AI 代理；AI 代理把圖表改成藍色，再自行截圖確認"></p>

ShoClip 是一款常駐選單列的免費桌面 App，支援 macOS 和 Ubuntu，還附有可在終端機使用的 `shoclip` 指令。無需註冊帳號，ShoClip 也不會把你擷取的內容傳送到任何地方。

- **[下載 Mac 版](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)**（Apple 晶片，macOS 14 或以上版本）
- **[下載 Linux 版](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)**（Ubuntu 26.04 或以上版本，x64）

arm64 版和其他安裝方式，請參閱[安裝](#安裝)。

## 功能

### 擷取後直接交出去

<img src="../images/paste.zh-Hant.webp" width="552" alt="用 ⌘V 把擷取的影像貼到 AI 代理的輸入框">

- 按 ⇧⌘1 並拖移可擷取影像，按 ⇧⌘2 並拖移可錄製影片。放開後開始錄製，按「停止」結束。
- 在 AI 代理的輸入框按 ⌘V 貼上，或從螃蟹的鉗子上拖過去。檔案也會留在桌面上，你可以改存到其他檔案夾。
- 如果 AI 代理不能看影片，請[透過 MCP 連接](#連接-ai-代理)，然後對它說「看看我剛擷取的內容」。它會收到畫面發生變化的瞬間的影像。
- 同樣的內容也能貼到 Slack 或 GitHub 的 Pull Request，給別人看。

### AI 代理也能自行擷取

<img src="../images/ask.zh-Hant.webp" width="552" alt="AI 代理擷取螢幕，發現按鈕位置不對並修正">

[透過 MCP 連接](#連接-ai-代理)後，AI 代理會自行截圖和錄影，確認做出來的效果是否正確。你可以說「擷取模擬器的畫面，檢查一下間距」。錄製時會顯示紅色外框和停止按鈕，你可以隨時停止。

### 用影片留下執行的證據

<img src="../images/proof.zh-Hant.webp" width="552" alt="終端機裡執行測試期間，ShoClip 錄製視窗，並產生 after.mp4">

AI 代理說「可以用了」，你能親眼確認。`shoclip` 指令只在測試等指令執行期間錄製，儲存為 MP4，並傳回該指令的結束代碼。

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

在 Ubuntu 上，請用 `--region 0,0,640,720` 代替 `--window`。

### 多個同時進行

錄製期間可以開始下一個錄製，也可以擷取影像。每個錄製都有自己的停止按鈕，擷取的內容會並排顯示。錄製時還能移動區域或調整大小。

## 連接 AI 代理

在「設定」>「AI 代理」中選擇你使用的 AI 代理，然後按「在終端機中執行」。也可以自己執行對應的指令：

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

其他 AI 代理，請把帶有上述完整路徑的 `shoclip mcp` 註冊為 stdio 伺服器。

AI 代理擷取預設為開啟。開啟期間，同一台電腦上的其他程式也能透過 ShoClip 擷取。可以在「設定」>「AI 代理」中關閉。

## 安裝

### macOS

需要配備 Apple 晶片的 Mac 和 macOS 14 或以上版本。下載 [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)，打開後將 ShoClip 拖到「應用程式」。首次擷取時，macOS 會要求螢幕錄製權限。

如果要使用 `shoclip` 指令，請建立連結：

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

需要 Ubuntu 26.04 或以上版本的標準桌面。下載 [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) 或 [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) 套件，用 apt 安裝。其中包含 `shoclip` 指令。

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### 用指令安裝

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

無論是 macOS 還是 Ubuntu，下面這行指令都會安裝 App 和 `shoclip` 指令。再次執行即可更新。

有新版本時，ShoClip 會自動發現。你可以從它的選單更新。

### 從原始碼建置

需要 [Rust](https://rustup.rs)、[Node.js](https://nodejs.org) 24 和 [pnpm](https://pnpm.io)。在 Mac 上還需要 Xcode 命令列工具。

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## 快速鍵

| | Mac | Ubuntu |
| --- | --- | --- |
| 擷取影像 | ⇧⌘1 | Ctrl+Shift+1 |
| 錄製影片 | ⇧⌘2 | Ctrl+Shift+2 |
| 取消選取區域 | Esc | Esc |
| 關閉擷取的內容 | Esc | Esc |
| 播放或暫停錄好的影片 | Space | Space |
| 將擷取的內容丟到垃圾桶 | ⇧⌘⌫ | 使用按鈕 |

在 Ubuntu 上，請先把指標移到擷取的內容上，再按 Esc 或空白鍵。快速鍵可以在設定中更改。其他用法請參閱[指南（英文）](../GUIDE.md)。

## 隱私權

擷取的內容和設定都留在你的電腦上。ShoClip 只為更新而連線：啟動時和每小時向 GitHub 查詢一次新版本，並在你要求時下載。可以在設定中關閉自動檢查。交給 AI 代理的內容，會傳送到該代理使用的 AI 服務。詳情請參閱[隱私權政策（英文）](https://shoclip.pages.dev/privacy)。

## 已知限制

- 不能錄製聲音和相機，也沒有編輯功能。
- GIF 錄到 1 分鐘會停止，可以在設定中延長到 10 分鐘。MP4 一開始沒有長度限制。
- Ubuntu 版的影片只有 MP4（VP9）。X 等服務要求 H.264，請先轉換再發布。
- 在 Ubuntu 上，AI 代理和 `shoclip` 指令只能擷取顯示器或其中一部分，不能指定視窗。
- Ubuntu 版在 arm64 虛擬機中測試過，尚未在 x64 電腦上測試。

## 參與開發

[CONTRIBUTING.md](../../CONTRIBUTING.md) 介紹了準備工作、檢查方法和設計文件（日文）。

## 授權條款

[MIT](../../LICENSE)。所用函式庫的授權條款列在 App 的「設定」>「關於」中。

ShoClip 是非官方專案，與 Anthropic、OpenAI、Google、xAI、OpenCode 沒有關聯，也未獲得其認可。產品名稱和標誌歸各自所有者所有。
