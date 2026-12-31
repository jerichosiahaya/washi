# Washi

A paper sticky note for the Windows desktop. It looks like an old recipe card, held up with washi tape and a pressed flower.

This is an early version. It has one note.

## What works now

- **One note on your desktop.** It has no window frame and no taskbar button.
- **Drag it.** Hold the tape or the bare paper around the writing.
- **Write on it.** It has a title and ruled lines. The card straightens while you type.
- **Pin it.** Press the pin in the corner to keep the note over other windows. Unpinned, other windows can cover it.
- **It remembers.** The words, the place and the pin come back after a restart.
- **Tray icon.** Click it to bring the note to the front. Right-click it to quit.
- **Memory test.** The tray menu can open 7 extra notes. They are not saved.

## What is planned

- Many notes, with new, peel off and put back
- Three themes: cottage garden, seventies folk and mushroom forest
- More papers, tapes, flowers and handwriting
- Notes for clip times and client feedback
- Notes that appear with a chosen app
- Start with Windows, a paper sound and an installer

## Run it on Windows

You need 64-bit Windows 11, or Windows 10 with the [WebView2 runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Windows 11 already has it.

There is no release yet. To get the app file:

1. Sign in to GitHub and open the **Actions** tab of this repo.
2. Open the newest green **Windows app** run.
3. Download **Washi-windows** and unzip it.
4. Open `washi.exe`. There is nothing to install.

The app is not signed, so Windows may say "Windows protected your PC". Choose **More info**, then **Run anyway**, only if you trust where the file came from.

## Where the note is saved

`%APPDATA%\io.github.jerichosiahaya.washi\notes.json`

It is a plain text file on your PC. Washi does not send your note anywhere. To remove Washi, quit it from the tray, delete `washi.exe`, then delete that folder and the one with the same name in `%LOCALAPPDATA%`.

## Build it

You need [Rust](https://rustup.rs) and, on Windows, the [Visual Studio C++ build tools](https://v2.tauri.app/start/prerequisites/). You don't need Node.

```sh
cd src-tauri
cargo test
cargo build --release
```

The app file is `src-tauri/target/release/washi.exe`.

`scripts/check-windows.ps1` runs the app on a real Windows desktop. It types, drags, pins, restarts and measures memory. It moves the mouse, so leave the PC alone while it runs. GitHub Actions runs it on every push.

## How it is made

| Part | Where |
| --- | --- |
| Windows, tray and pin | `src-tauri/src/main.rs` |
| Saving | `src-tauri/src/store.rs` |
| The paper | `ui/` |

It uses [Tauri 2](https://v2.tauri.app). The handwriting font is [Gaegu](https://fonts.google.com/specimen/Gaegu), under the SIL Open Font License in `ui/fonts/OFL.txt`.
