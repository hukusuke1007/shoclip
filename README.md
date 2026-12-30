<p align="center"><img src="apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">A macOS menu bar app that records or captures any part of your screen with one drag</p>

<p align="center">English | <a href="docs/readme/README.ja.md">日本語</a></p>

Turn part of your screen into a video as quickly as you take a screenshot with ⌘⇧4. Recording starts when you finish dragging. When you stop, the video is ready to paste into Slack, X, or a GitHub pull request.

## Usage

1. Press ⌘⇧7 and drag over the area. Recording starts when you let go.
2. Press ⌘⇧7 again, or click Stop next to the area.
3. Press ⌘V where you want the video. It’s also saved to your desktop.

For an image, press ⌘⇧6 and drag. It’s taken when you let go, and goes to the clipboard and the desktop in the same way.

Press Esc to cancel while you’re selecting. The frame and the Stop button don’t appear in the video.

To move the area while you’re recording, drag the red frame, or the arrows next to the time. The recording follows it within the same display. If the Stop button or a message is in your way, drag it somewhere else.

The thumbnail that appears next to the area can be dragged into another app. After it disappears, choose Copy Last Image or Copy Last Video from the menu to bring it back.

The crab in the menu bar moves its claws while ShoClip is processing a capture.

### Handing captures to an agent

Paste an image with ⌘V right after you take it, or drag its thumbnail.

For a video, click Copy for Agent after you stop. The clipboard then holds the video and images that show, with timestamps, the moments when the screen changed. Agents that can’t watch videos can follow along from the images.

T3 Code receives the files as attachments. Terminals such as cmux and Ghostty receive their paths, which Claude Code and Codex can read.

### Settings

Choose Settings from the menu bar icon.

| Setting | Options |
| --- | --- |
| Image format | PNG, JPEG |
| Video format | MP4 (up to 10 minutes), GIF (up to 1 minute) |
| Video frame rate | 15, 30, or 60 fps for MP4. 10 or 20 fps for GIF |
| Image folder, video folder | Desktop, Movies, Downloads, or any folder |
| Image shortcut, video shortcut | Two or more modifier keys with a letter, a number, or F1–F12 |
| Language | English, French, Portuguese, Italian, Spanish, Japanese, Korean, and Chinese (Simplified and Traditional). Follows macOS at first, or English if your language isn’t supported |
| Open at login | Off at first |
| Check for new versions automatically | On at first |

Choose JPEG for smaller files. PNG keeps small text sharper.

If another app uses the same shortcut, both apps respond. Change one of them.

ShoClip has no audio, camera, editing, or upload features. It never sends your captures anywhere. The only thing it goes online for is updates: it asks GitHub whether there’s a new version, and installs one only when you tell it to.

## Running it

ShoClip needs macOS 14 or later. There are no downloads yet, so build it yourself. Install [Rust](https://rustup.rs/), Node.js 24, pnpm, and the Xcode command line tools, then run:

```sh
pnpm install
pnpm run app
```

This builds `target/quick/bundle/macos/ShoClip.app` and opens it. macOS asks for permission to record the screen the first time.

## Troubleshooting

- **“Couldn’t save” appeared.** Your capture hasn’t been lost. Click Save Elsewhere…, or choose Save Unsaved Items… from the menu. After you quit, it stays in `~/Library/Caches/app.product.shoclip/recordings/` for 7 days.
- **macOS asks for permission again after a rebuild.** Without a Developer ID certificate, macOS treats each local build as a different app, and capturing fails even if ShoClip looks turned on. In System Settings, remove ShoClip from Screen & System Audio Recording, then allow it again. If your Mac has a certificate, `pnpm run app` signs with it and the permission carries over.
- **The menu bar icon is missing.** macOS hides icons when there are too many. The shortcuts still work. To see the settings, open ShoClip again from Finder.

## Development

[CONTRIBUTING.md](CONTRIBUTING.md) covers the workflow and checks. Decisions are in the [requirements](docs/REQUIREMENTS.md) and the [design](docs/DESIGN.md), and measurements in [progress](docs/PROGRESS.md). These documents are in Japanese.

## License

[MIT](LICENSE)
