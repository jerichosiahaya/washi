<p align="center">
  <img src="docs/logo.svg" alt="Washi" width="380">
</p>

<p align="center">A paper sticky note for your Windows desktop, held up with washi tape and a pressed flower.</p>

<p align="center">
  <img src="docs/screenshot.png" alt="A cream recipe card with ruled lines, pink gingham tape, a red pin and a pink flower. It lists three things to do today." width="700">
</p>

<p align="center"><sub>The real note at double size, from a test build on Linux. The Windows app draws the same card.</sub></p>

Washi is an early version. It has one note.

## What it does

| You can | How |
| --- | --- |
| **Drag** | Hold the tape or the bare paper and put the note anywhere. |
| **Write** | Add a title and your words. The card straightens while you type. |
| **Pin** | Press the pin to keep the note over other windows. Unpinned, they can cover it. |
| **Restart** | Your words, the place and the pin come back after a restart. |
| **Find** | Click the tray icon to bring the note to the front. |

The note has no window frame and no taskbar button. To quit, right-click the tray icon.

## Get it

You need 64-bit Windows 11, or Windows 10 with the [WebView2 runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

1. Open [the newest release](https://github.com/jerichosiahaya/washi/releases).
2. Download the file that ends in **Rust.exe**.
3. Open it. There is nothing to install.

The app is not signed, so Windows may say "Windows protected your PC". If you trust this repo, choose **More info**, then **Run anyway**.

The file that ends in **Blood.exe** is an experiment: [the same note written in Blood](https://github.com/jerichosiahaya/washi/tree/blood/blood).

## Your note stays on your PC

Washi saves to one plain file and sends your note nowhere:

```
%APPDATA%\io.github.jerichosiahaya.washi\notes.json
```

To remove Washi, quit it and delete the file you downloaded. Then delete the `io.github.jerichosiahaya.washi` folder in both `%APPDATA%` and `%LOCALAPPDATA%`.

## What is planned

- [ ] Many notes, with new, peel off and put back
- [ ] Three themes: cottage garden, seventies folk and mushroom forest
- [ ] More papers, tapes, flowers and handwriting
- [ ] Notes for clip times and client feedback
- [ ] Notes that appear with a chosen app
- [ ] Start with Windows, a paper sound and an installer

## Build it

You need [Rust](https://rustup.rs) and the [Visual Studio C++ build tools](https://v2.tauri.app/start/prerequisites/). You don't need Node.

```sh
cd src-tauri
cargo test
cargo build --release
```

The app file is `src-tauri/target/release/washi.exe`.

| Part | Where |
| --- | --- |
| Windows, tray and pin | `src-tauri/src/main.rs` |
| Saving | `src-tauri/src/store.rs` |
| The paper | `ui/` |
| Desktop check | `scripts/check-windows.ps1` |

The desktop check types, drags, pins and restarts the real app, then measures its memory. GitHub Actions runs it on every push. It moves the mouse, so leave the PC alone if you run it yourself. The tray menu can also open 7 extra notes for a memory test. Those are not saved.

### Make a release

Push a version tag on `main`, such as `v0.2.0`. GitHub Actions builds and tests both versions, then publishes them with the text in `docs/release-notes.md`. Change that text and the version numbers first.

## Made with

[Tauri 2](https://v2.tauri.app) and the handwriting font [Gaegu](https://fonts.google.com/specimen/Gaegu), which is under the [SIL Open Font License](ui/fonts/OFL.txt).
