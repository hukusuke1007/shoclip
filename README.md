<p align="center"><img src="apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">The clip tool for AI agents</p>

<p align="center">English | <a href="docs/readme/README.ja.md">日本語</a></p>

Show an agent what’s on your screen instead of describing it. ShoClip lives in the macOS menu bar and turns any part of the screen into an image or a video with one drag, ready to paste or drop into Claude Code, Codex, T3 Code, or cmux.

- **You show the agent.** Drag over a bug, press ⌘V. For a video, the agent also gets images of the moments that changed, so it can follow along even if it can’t watch videos.
- **The agent looks for itself.** Over [MCP](#letting-agents-capture-by-themselves), an agent can take screenshots and record windows to check its own work.
- **It works for people too.** Paste the same clip into Slack, X, or a GitHub pull request.

## Usage

1. Press ⌘⇧7 and drag over the area. Recording starts when you let go.
2. Press ⌘⇧7 again, or click Stop next to the area.
3. Press ⌘V where you want the video. It’s also saved to your desktop.

For an image, press ⌘⇧6 and drag. It’s taken when you let go, and goes to the clipboard and the desktop in the same way.

Press Esc to cancel while you’re selecting. The frame and the Stop button don’t appear in the video.

To move the area while you’re recording, drag the red frame, or the arrows next to the time. The recording follows it within the same display. If the Stop button or a message is in your way, drag it somewhere else.

When it’s done, a crab holds out your capture next to the area. Drag the capture into another app to hand it over. After the crab disappears, choose Copy Last Video from the menu to bring a video back, or Show Last Image in Finder to find an image.

The crab in the menu bar moves its claws while ShoClip is processing a capture.

### Handing captures to an agent

Paste an image with ⌘V right after you take it, or drag it out of the crab’s claws. If you change your mind, drop it back on the crab. Esc closes the message.

For a video, click For agent after you stop. The clipboard then holds the video and images that show, with timestamps, the moments when the screen changed. Agents that can’t watch videos can follow along from the images.

T3 Code receives the files as attachments. Terminals such as cmux and Ghostty receive their paths, which Claude Code and Codex can read.

#### Attaching without pasting

ShoClip can press ⌘V for you. In Settings > Agents, turn on Attach to the focused input, then allow ShoClip:

1. Click Open System Settings. System & App Protection Override opens.
2. Click +, and choose ShoClip.
3. Click Override System Protections, check each item, and allow it.

This lets ShoClip control every app, so there’s nothing to add later. To limit it, click Choose Apps in step 3 instead, add the apps you want to attach to, and set each one to Always.

Before macOS 27.3, turn on ShoClip under Accessibility instead. From then on, a capture goes into the input you were typing in. It’s never submitted for you.

It works in T3 Code, cmux, Ghostty, Grok Build, and VS Code, and you can turn each one off. Slack is off at first because it uploads a file as soon as it’s pasted, before you post the message. Videos are attached together with the images for agents.

- In a terminal, the path goes in even if you’re at a shell prompt or in vim.
- Code editors, search fields, commit messages, and password fields are skipped.
- ShoClip checks what kind of field has the focus, but never reads what’s in it.

### Letting agents capture by themselves

ShoClip includes an MCP server. It’s off until you turn it on.

1. In Settings > Agents, turn on Allow capturing via MCP.
2. Next to Setup command, choose Claude Code, Codex, agy, OpenCode, or Grok. The command appears below it. Click Copy, and run it in a terminal.

For other agents, register this as a stdio server:

```json
{ "mcpServers": { "shoclip": { "command": "/Applications/ShoClip.app/Contents/MacOS/shoclip", "args": ["mcp"] } } }
```

Change the path if ShoClip is somewhere else. Then ask for something like “take a screenshot of the Simulator and check the spacing” or “look at what I just captured.”

| Tool | What it does |
| --- | --- |
| `list_targets` | Lists the displays and the open windows |
| `take_screenshot` | Captures a window, a display, or a part of either. Windows are captured even when covered |
| `start_recording` | Records a window’s area, a display, or a part of either. Stops by itself after 2 minutes unless told otherwise |
| `stop_recording` | Returns images of the moments that changed, and the MP4 |
| `get_last_capture` | Returns the last thing you captured |

While this is on, any program running under your account can capture your screen through ShoClip without its own permission, and what an agent captures goes to that agent’s AI service. Turn it off when you don’t need it. The crab moves its claws when an agent takes a screenshot. When it records, you see the same red frame and Stop button as usual, and you can stop it.

Agents’ captures don’t touch your clipboard or your folders. They’re kept in `~/Library/Caches/app.product.shoclip/frames/` for 7 days.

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
| Open at login | On at first |
| Attach to the focused input | Off at first |
| Allow capturing via MCP | Off at first |
| Check for new versions automatically | On at first |

Choose JPEG for smaller files. PNG keeps small text sharper.

If another app uses the same shortcut, both apps respond. Change one of them.

To use ⇧⌘4 in ShoClip, first turn off the macOS shortcut: **System Settings → Keyboard → Keyboard Shortcuts… → Screenshots**.

ShoClip has no audio, camera, editing, or upload features. ShoClip itself never sends your captures anywhere. The only thing it goes online for is updates: it asks GitHub whether there’s a new version, and installs one only when you tell it to.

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
- **Nothing is attached after you chose apps for ShoClip.** Apps added with Choose Apps start as Ask First, and ShoClip doesn’t attach to them. Click ⓘ next to ShoClip and set the app to Always.
- **ShoClip isn’t listed under Accessibility.** Since macOS 27.3, that list only shows assistive apps such as screen readers. Add ShoClip under [System & App Protection Override](#attaching-without-pasting).
- **The menu bar icon is missing.** macOS hides icons when there are too many. The shortcuts still work. To see the settings, open ShoClip again from Finder.

## Development

[CONTRIBUTING.md](CONTRIBUTING.md) covers the workflow and checks. Decisions are in the [requirements](docs/REQUIREMENTS.md) and the [design](docs/DESIGN.md), and measurements in [progress](docs/PROGRESS.md). These documents are in Japanese.

## License

[MIT](LICENSE)
