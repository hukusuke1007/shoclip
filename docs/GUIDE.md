# ShoClip guide

English | [日本語](GUIDE.ja.md)

Everything ShoClip does, in detail. For what it is and how to install it, see the [README](../README.md).

## Usage

This section describes the Mac. For what’s different on Ubuntu, see [On Ubuntu](#on-ubuntu).

1. Press ⌘⇧2 and drag over the area. Recording starts when you let go.
2. Click Stop next to the area, or the crab in the menu bar.
3. Press ⌘V where you want the video. It’s also saved to your desktop.

For an image, press ⌘⇧1 and drag. It’s taken when you let go, and goes to the clipboard and the desktop in the same way.

You can take images and start more recordings while one is running. Each recording has its own Stop button. With two or more running, click the crab and choose Stop All Recordings to end them together. Captures line up side by side when they’re done.

Press Esc to cancel while you’re selecting. To throw away a recording, press Esc right after it starts, or click Cancel at the bottom left of the area: nothing is saved. Once you click or type in another app, Esc goes to that app. To cancel with Esc after that, move the pointer onto the Stop button or the red frame first. The frame and the buttons don’t appear in the video.

To make the area larger while you’re recording, drag an edge or a corner of the red frame. The recording changes when you let go. The finished video is large enough for every size you used, with black around the smaller part.

To move the area, drag the arrows next to the time, or hold ⌘ and drag inside the frame. The recording follows it within the same display. If the Stop button or a message is in your way, drag it somewhere else.

When it’s done, a crab holds out your capture next to the area. Drag the capture into another app to hand it over. Click a video to play or pause it right there, or press Space while the pointer is over it. To resize a video, drag an edge or a corner, pinch on the trackpad, or use the button at the right end of the playback bar.

The check mark above the capture closes it and keeps the file. The trash button, or ⇧⌘⌫, moves the file to the Trash. If you do nothing, the crab leaves after 10 seconds and the file stays. To change how long it waits, go to Settings > Capture > Close automatically and choose from 5 to 60 seconds, or Never to keep each capture until you close it. The change applies from your next capture. Once you’ve played a video, it always waits until you close it.

Captures take Esc and ⇧⌘⌫ for their first 10 seconds, and for longer if you don’t click or type in another app. After that, the keys go to the app you’re using. To use them on a capture again, move the pointer onto it first.

After the crab disappears, choose Show Last Video in Finder or Show Last Image in Finder from the menu to find it.

The crab in the menu bar moves its claws while ShoClip is processing a capture.

## Handing captures to an agent

Paste an image with ⌘V right after you take it, or drag it out of the crab’s claws. If you change your mind, drop it back on the crab. Esc closes finished captures one at a time: the one under the pointer first, then the newest.

Agents that can’t watch videos can still follow one: once they’re [connected through MCP](#letting-agents-capture-by-themselves), ask them to “look at what I just captured.” They get images that show, with timestamps, the moments when the screen changed.

T3 Code receives the files as attachments. Terminals such as cmux and Ghostty receive their paths, which Claude Code and Codex can read.

## Letting agents capture by themselves

ShoClip includes an MCP server. It’s on from the start, and agents can use it once you register it with them.

In Settings > Agents, choose Codex, Claude Code, Antigravity, Grok Build, or OpenCode, then click Run in Terminal. Terminal opens and runs the command shown above the button. You can also copy the command and run it yourself.

Global registers ShoClip for all your projects. Project registers it for one: click Run in Folder… and pick the project’s folder. The agent’s configuration file in that folder will contain the path to ShoClip on your Mac, so think twice before committing it. Codex reads that file only in projects you’ve told it to trust.

For other agents, register this as a stdio server:

```json
{ "mcpServers": { "shoclip": { "command": "/Applications/ShoClip.app/Contents/MacOS/shoclip", "args": ["mcp"] } } }
```

Change the path if ShoClip is somewhere else. Then ask for something like “take a screenshot of the Simulator and check the spacing” or “look at what I just captured.”

| Tool | What it does |
| --- | --- |
| `list_targets` | Lists the displays and the open windows |
| `take_screenshot` | Captures a window, a display, or a part of either. With neither named, it’s the main display. Windows are captured even when covered. One that’s completely hidden may come out blank or out of date, and the agent is told so |
| `start_recording` | Records a window’s area, a display, or a part of either. With neither named, it’s the main display. Other windows on top are recorded too. Without a length, it records until it’s stopped, up to 2 minutes |
| `stop_recording` | Returns images of the moments that changed, and the MP4. If the recording was given a length, it waits until then |
| `get_last_capture` | Returns the last thing you captured |
| `get_save_folders` | Returns the folders your own captures are saved in, and the one for agents’ captures |

While this is on, any program running under your account can capture your screen through ShoClip without its own permission, by MCP or with the `shoclip` command. What an agent captures goes to that agent’s AI service. If you don’t need it, turn off Allow capturing via MCP and commands in Settings > Agents. The crab moves its claws when an agent takes a screenshot. When it records, you see the same red frame and Stop button as usual, and you can stop it.

Agents’ captures don’t touch your clipboard or your folders. They’re kept in `~/Library/Caches/app.product.shoclip/frames/` for 7 days.

## Capturing from the terminal

The `shoclip` command does the same from a terminal, a script, or an agent that isn’t connected through MCP. If you installed ShoClip on a Mac from the `.dmg`, make a link to the command inside the app. Change the path if ShoClip is somewhere else:

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

If your shell can’t find `shoclip` after that, add `~/.local/bin` to your `PATH`. ShoClip has to be running.

The most useful one records a test while it runs:

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

| Command | What it does |
| --- | --- |
| `shoclip shot` | Takes a screenshot and prints the path of the PNG |
| `shoclip record -- <command>` | Records an MP4 while the command runs, and exits with the command’s exit code |
| `shoclip list` | Lists the displays and the open windows with their IDs |
| `shoclip last` | Prints the path of the last thing you captured. With `--frames`, prints images of the moments that changed in a video |
| `shoclip folders` | Prints the folders captures are saved in |

- `shot` and `record` capture the main display unless you pass `--window` or `--display`. `--region x,y,width,height` narrows it down.
- `--window` takes an ID, or a part of the app’s name or the window’s title. If two or more windows match, nothing is captured and you get a list to choose from.
- If a window is completely hidden behind others, the image from `shot` may be blank or out of date. `shot` says so on standard error.
- If the window isn’t open yet, `record` starts the command first and begins recording when the window appears.
- `-o` saves to a file of your choice, replacing one with the same name. Without it, the capture is only kept for 7 days, in the same folder as agents’ captures.
- `record` stops at 10 minutes. If you press Stop or it reaches the limit, the command keeps running.

To have an agent use it, add this to your `AGENTS.md` or `CLAUDE.md`:

```md
To check how the app looks, run `shoclip shot --window <app or title>` and read the PNG it prints.
To record a test, run `shoclip record --window <app or title> -o after.mp4 -- <test command>`.
```

If you use Claude Code’s sandbox, allow ShoClip’s socket in `settings.json`:

```json
{ "sandbox": { "network": { "allowUnixSockets": ["~/Library/Application Support/app.product.shoclip/agent.sock"] } } }
```

## Settings

Choose Settings from the menu bar icon.

| Setting | Options |
| --- | --- |
| Image format | PNG, JPEG |
| Video format | MP4, GIF |
| Video frame rate | 15, 30, or 60 fps for MP4. 10 or 20 fps for GIF |
| Maximum length | No limit (at first), or 1, 5, 10, 30, or 60 minutes for MP4. 1 (at first), 3, 5, or 10 minutes for GIF |
| Image folder, video folder | Desktop, Movies, Downloads, or any folder |
| Image shortcut, video shortcut, Move to Trash shortcut | Two or more modifier keys with a letter, a number, ⌫, or F1–F12 |
| Play sound when saved (images) | On at first |
| Play sound on start and save (videos) | On at first |
| Appearance | Auto (follows macOS), Light, or Dark |
| Language | English, French, Portuguese, Italian, Spanish, Japanese, Korean, and Chinese (Simplified and Traditional). Follows macOS at first, or English if your language isn’t supported |
| Open at login | On at first |
| Allow capturing via MCP and commands | On at first |
| Check for new versions automatically | On at first |

Choose JPEG for smaller files. PNG keeps small text sharper.

If another app uses the same shortcut, both apps respond. Change one of them.

To use ⇧⌘4 in ShoClip, first turn off the macOS shortcut: **System Settings → Keyboard → Keyboard Shortcuts… → Screenshots**.

ShoClip has no audio, camera, editing, or upload features. ShoClip itself never sends your captures anywhere. The only thing it goes online for is updates: it asks GitHub whether there’s a new version, and installs one only when you tell it to.

## On Ubuntu

ShoClip runs on Ubuntu 26.04 or later with the standard desktop. It works as described above, with these differences:

- The shortcuts are Ctrl+Shift+1 for an image and Ctrl+Shift+2 for a video. Change them in Ubuntu’s settings. The shortcut buttons in ShoClip’s settings take you there.
- Before the first capture, Ubuntu asks you to share the screen. Choose your displays and keep “Remember this selection” on, and it won’t ask again until you add a display.
- To throw away a recording with Esc, always rest the pointer on the Stop button or the red frame for a moment first, even right after it starts. While it rests there, the app you’re recording loses focus, and the video can show that.
- Esc closes a finished capture only while the pointer is over it. The Trash shortcut doesn’t work; use the button.
- To move the area while you’re recording, drag the arrows next to the time.
- The Stop and Cancel buttons hide when there’s no room for them outside the area. Stop from the crab in the top bar.
- Videos are MP4 only, encoded in VP9. Browsers play them, but some services ask for H.264. X is one of them, so convert the video before you post it there.
- Agents and the `shoclip` command can capture a display or a part of one, but not a window.
- Captures by agents are kept in `~/.cache/app.product.shoclip/frames/`, and ones that couldn’t be saved in `~/.cache/app.product.shoclip/recordings/`. The socket is `~/.config/app.product.shoclip/agent.sock`.

The package also installs the `shoclip` command. In an agent’s configuration, the command is `/usr/bin/shoclip`.

## Troubleshooting

- **“Couldn’t save” appeared.** Your capture hasn’t been lost. Click Save Elsewhere…, or choose Save Unsaved Items… from the menu. After you quit, it stays in `~/Library/Caches/app.product.shoclip/recordings/` for 7 days.
- **macOS asks for permission again after a rebuild.** Without a Developer ID certificate, macOS treats each local build as a different app, and capturing fails even if ShoClip looks turned on. In System Settings, remove ShoClip from Screen & System Audio Recording, then allow it again. If your Mac has a certificate, `pnpm run app` signs with it and the permission carries over.
- **The menu bar icon is missing.** macOS hides icons when there are too many. The shortcuts still work. To see the settings, open ShoClip again from Finder.
