<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">为 AI 智能体打造的截取工具</p>

<p align="center"><a href="https://shoclip.pages.dev/zh-hans/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#安装"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#安装"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#连接智能体"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#连接智能体"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#连接智能体"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#连接智能体"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#连接智能体"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  简体中文 |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## 让智能体看到你屏幕上的情况

在屏幕上拖移选取区域，截成图像或录成视频，直接交给智能体。通过 MCP 连接后，智能体也能自行截取屏幕。

<p align="center"><img src="../images/story.zh-Hans.webp" width="720" alt="把图表截成图像并录成视频，拖给智能体；智能体把图表改成蓝色，再自行截屏确认"></p>

ShoClip 是一款常驻菜单栏的免费桌面 App，支持 macOS 和 Ubuntu，还附带可在终端使用的 `shoclip` 命令。无需注册帐户，ShoClip 也不会把你截取的内容发送到任何地方。

- **[下载 Mac 版](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)**（Apple 芯片，macOS 14 或更高版本）
- **[下载 Linux 版](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)**（Ubuntu 26.04 或更高版本，x64）

arm64 版和其他安装方式，请参阅[安装](#安装)。

## 功能

### 截取后直接交出去

<img src="../images/paste.zh-Hans.webp" width="552" alt="用 ⌘V 把截取的图像粘贴到智能体的输入框">

- 按 ⇧⌘1 并拖移可截取图像，按 ⇧⌘2 并拖移可录制视频。松开后开始录制，点按“停止”结束。
- 在智能体的输入框按 ⌘V 粘贴，或从螃蟹的钳子上拖过去。文件也会留在桌面上，你可以改存到其他文件夹。
- 如果智能体不能看视频，请[通过 MCP 连接](#连接智能体)，然后对它说“看看我刚截取的内容”。它会收到画面发生变化的瞬间的图像。
- 同样的内容也能粘贴到 Slack 或 GitHub 的 Pull Request，给别人看。

### 智能体也能自行截取

<img src="../images/ask.zh-Hans.webp" width="552" alt="智能体截取屏幕，发现按钮错位并修正">

[通过 MCP 连接](#连接智能体)后，智能体会自行截屏和录屏，确认做出来的效果是否正确。你可以说“截取模拟器的画面，检查一下间距”。录制时会显示红色边框和停止按钮，你可以随时停止。

### 用视频留下运行的证据

<img src="../images/proof.zh-Hans.webp" width="552" alt="终端里运行测试期间，ShoClip 录制窗口，并生成 after.mp4">

智能体说“可以用了”，你能亲眼确认。`shoclip` 命令只在测试等命令运行期间录制，保存为 MP4，并返回该命令的退出码。

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

在 Ubuntu 上，请用 `--region 0,0,640,720` 代替 `--window`。

### 多个同时进行

录制期间可以开始下一个录制，也可以截取图像。每个录制都有自己的停止按钮，截取的内容会并排显示。录制时还能移动区域或调整大小。

## 连接智能体

在“设置”>“智能体”中选择你使用的智能体，然后点按“在终端中运行”。也可以自己运行对应的命令：

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

其他智能体，请把带有上述完整路径的 `shoclip mcp` 注册为 stdio 服务器。

智能体截取默认为打开。打开期间，同一台电脑上的其他程序也能通过 ShoClip 截取。可以在“设置”>“智能体”中关闭。

## 安装

### macOS

需要搭载 Apple 芯片的 Mac 和 macOS 14 或更高版本。下载 [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)，打开后将 ShoClip 拖到“应用程序”。首次截取时，macOS 会请求录屏权限。

如果要使用 `shoclip` 命令，请创建链接：

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

需要 Ubuntu 26.04 或更高版本的标准桌面。下载 [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) 或 [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) 软件包，用 apt 安装。其中包含 `shoclip` 命令。

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### 用命令安装

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

无论是 macOS 还是 Ubuntu，下面这行命令都会安装 App 和 `shoclip` 命令。再次运行即可更新。

有新版本时，ShoClip 会自动发现。你可以从它的菜单更新。

### 从源代码构建

需要 [Rust](https://rustup.rs)、[Node.js](https://nodejs.org) 24 和 [pnpm](https://pnpm.io)。在 Mac 上还需要 Xcode 命令行工具。

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## 快捷键

| | Mac | Ubuntu |
| --- | --- | --- |
| 截取图像 | ⇧⌘1 | Ctrl+Shift+1 |
| 录制视频 | ⇧⌘2 | Ctrl+Shift+2 |
| 取消选取区域 | Esc | Esc |
| 关闭截取的内容 | Esc | Esc |
| 播放或暂停录好的视频 | Space | Space |
| 将截取的内容移到废纸篓 | ⇧⌘⌫ | 使用按钮 |

在 Ubuntu 上，请先把指针移到截取的内容上，再按 Esc 或空格键。快捷键可以在设置中更改。其他用法请参阅[指南（英文）](../GUIDE.md)。

## 隐私

截取的内容和设置都留在你的电脑上。ShoClip 只为更新而联网：启动时和每小时向 GitHub 查询一次新版本，并在你要求时下载。可以在设置中关闭自动检查。交给智能体的内容，会发送到该智能体使用的 AI 服务。详情请参阅[隐私政策（英文）](https://shoclip.pages.dev/privacy)。

## 已知限制

- 不能录制声音和摄像头，也没有编辑功能。
- GIF 录到 1 分钟会停止，可以在设置中延长到 10 分钟。MP4 初始没有时长限制。
- Ubuntu 版的视频只有 MP4（VP9）。X 等服务要求 H.264，请先转换再发布。
- 在 Ubuntu 上，智能体和 `shoclip` 命令只能截取显示器或其中一部分，不能指定窗口。
- Ubuntu 版在 arm64 虚拟机中测试过，尚未在 x64 电脑上测试。

## 参与开发

[CONTRIBUTING.md](../../CONTRIBUTING.md) 介绍了准备工作、检查方法和设计文档（日文）。

## 许可证

[MIT](../../LICENSE)。所用库的许可证列在 App 的“设置”>“关于”中。

ShoClip 是非官方项目，与 Anthropic、OpenAI、Google、xAI、OpenCode 没有关联，也未获得其认可。产品名称和标志归各自所有者所有。
