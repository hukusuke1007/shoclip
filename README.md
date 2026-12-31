<p align="center"><img src="apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">The clip tool for AI agents</p>

<p align="center"><a href="https://shoclip.pages.dev/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#connect-your-agent"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#connect-your-agent"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#connect-your-agent"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#connect-your-agent"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#connect-your-agent"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  English |
  <a href="docs/readme/README.ja.md">日本語</a> |
  <a href="docs/readme/README.zh-Hans.md">简体中文</a> |
  <a href="docs/readme/README.zh-Hant.md">繁體中文</a> |
  <a href="docs/readme/README.ko.md">한국어</a> |
  <a href="docs/readme/README.es.md">Español</a> |
  <a href="docs/readme/README.fr.md">Français</a> |
  <a href="docs/readme/README.it.md">Italiano</a> |
  <a href="docs/readme/README.pt.md">Português</a>
</p>

---

## Capture your screen and hand it to your agent

Drag over the screen to capture it, then paste it into your AI agent. The agent can also capture the screen itself to check its work.

<p align="center"><img src="docs/images/story.en.webp" width="840" alt="A chart whose tooltip gets cut off at the right edge is recorded, the video is dragged to an agent, and the agent fixes it and takes a screenshot to check its own work"></p>

ShoClip is a free desktop app for macOS and Ubuntu that stays in the menu bar, plus a `shoclip` command. There’s no account, and ShoClip never sends your captures anywhere.

- **[Download for Mac](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)** (Apple silicon, macOS 14 or later)
- **[Download for Linux](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)** (Ubuntu 26.04 or later, x64)

For arm64 and other ways to install, see [Install](#install).

## What you can do

### Capture it, hand it over

<img src="docs/images/paste.en.webp" width="552" alt="A captured image is pasted into an agent’s input with ⌘V">

- Press ⇧⌘1 and drag to take an image, or ⇧⌘2 and drag to record a video. Recording starts when you let go and ends when you press Stop.
- Press ⌘V in your agent’s input, or drag the capture out of the crab’s claws. The file stays on your desktop, too, or in any folder you choose.
- If your agent can’t watch videos, [connect it over MCP](#connect-your-agent) and ask it to “look at what I just captured.” It gets images of the moments that changed.
- Paste the same capture into Slack or a GitHub pull request to show people.

### Your agent can capture, too

<img src="docs/images/ask.en.webp" width="552" alt="An agent takes a screenshot, finds a button out of place, and fixes it">

[Connected over MCP](#connect-your-agent), the agent takes screenshots and records the screen to check that its work looks right. Ask for something like “take a screenshot of the Simulator and check the spacing.” While it records, you see a red frame and a Stop button, and you can stop it.

### Get proof on video

<img src="docs/images/proof.en.webp" width="552" alt="A test runs in a terminal while ShoClip records the window, and after.mp4 is saved">

When your agent says “it works,” see for yourself. The `shoclip` command records while a test or any other command runs, saves an MP4, and exits with that command’s exit code.

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

On Ubuntu, use `--region 0,0,640,720` instead of `--window`.

### Several at once

Start another recording or take an image while one is running. Each recording has its own Stop button, and finished captures line up side by side. You can also move or resize the area while you record.

## Connect your agent

In Settings > Agents, choose your agent and click Run in Terminal. Or run the command for it yourself:

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

For any other agent, register `shoclip mcp`, with the full path above, as a stdio server.

Capturing by agents is on from the start. While it’s on, other programs on your computer can capture through ShoClip, too. You can turn it off in Settings > Agents.

## Install

### macOS

You need a Mac with Apple silicon and macOS 14 or later. Download [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg), open it, and drag ShoClip to Applications. macOS asks for permission to record the screen the first time.

To use the `shoclip` command, make a link to it:

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

You need Ubuntu 26.04 or later with the standard desktop. Download the package for [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) or [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) and install it with apt. It includes the `shoclip` command.

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### Install with a command

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

On either system, this installs the app and the `shoclip` command. Run it again to update.

ShoClip checks for new versions by itself. When there’s one, you can update from its menu.

### Build from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 24, [pnpm](https://pnpm.io), and, on a Mac, the Xcode command line tools.

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## Shortcuts

| | Mac | Ubuntu |
| --- | --- | --- |
| Take an image | ⇧⌘1 | Ctrl+Shift+1 |
| Record a video | ⇧⌘2 | Ctrl+Shift+2 |
| Cancel while selecting | Esc | Esc |
| Close a finished capture | Esc | Esc |
| Play or pause a finished video | Space | Space |
| Move a finished capture to the Trash | ⇧⌘⌫ | Use the button |

On Ubuntu, move the pointer over a finished capture before you press Esc or Space. You can change the shortcuts in Settings. Everything else is in the [guide](docs/GUIDE.md).

## Privacy

Your captures and settings stay on your computer. ShoClip goes online for only one thing: it asks GitHub for a new version when it starts and once an hour, and downloads it when you tell it to. You can turn the automatic check off in Settings. Whatever you hand to an agent goes to the AI service that agent uses. For details, see the [privacy policy](https://shoclip.pages.dev/privacy).

## Known limits

- There’s no sound, camera, or editing.
- A GIF stops at 1 minute. You can raise that to 10 in Settings. An MP4 has no limit at first.
- On Ubuntu, videos are MP4 (VP9) only. Some services, such as X, ask for H.264, so convert the video before you post it there.
- On Ubuntu, agents and the `shoclip` command can capture a display or a part of one, but not a window.
- The Ubuntu version has been tested in an arm64 virtual machine, but not yet on an x64 PC.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) covers the setup, the checks to run, and the design documents. These are in Japanese.

## License

[MIT](LICENSE). The licenses of the libraries it uses are listed in the app under Settings > About.

ShoClip is an unofficial project and is not affiliated with or endorsed by Anthropic, OpenAI, Google, xAI, or OpenCode. Product names and logos belong to their owners.
