# Washi in Blood

The same paper note as the [Rust version](../README.md), written in [Blood](https://github.com/anomalyco/blood) and drawn with its own `ui` library instead of a web page. It is an experiment: Blood is early pre-alpha, and its Windows support is experimental.

## How they compare

Both were measured by [the same check](../scripts/check-windows.ps1) on the same GitHub Actions Windows machine, on January 1, 2027. That machine has no real graphics card, so a normal PC will show other numbers.

| | Blood | Rust |
| --- | --- | --- |
| **Memory, 1 note** | 34 MB | 61 MB |
| **Memory, 8 notes** | 182 MB | 162 MB |
| **App file** | 3.6 MB | 6.4 MB |
| **Processes, 1 note** | 1 | 7 |

Each Blood window keeps its own sheet of drawn letters, so every extra note costs about 21 MB. An extra Rust note costs about 14 MB.

## What is different

- The card always sits straight. In Rust it tilts until you type. Blood can't turn a card on Windows yet.
- The mouse wheel doesn't scroll a long note. Move the cursor down instead.
- Undo takes back one letter at a time.
- It saves to its own folder, `%APPDATA%\io.github.jerichosiahaya.washi-blood`, so both versions can run side by side.
- It writes the handwriting font to your temporary folder, because Windows reads fonts for Blood from files.

Everything else works the same: dragging, writing, the pin, coming back after a restart, one running copy, and the tray icon with its memory test.

## Get it

There is no release. Sign in to GitHub, open [the newest build](https://github.com/jerichosiahaya/washi/actions/workflows/blood.yml?query=branch%3Ablood+is%3Asuccess) and download **Washi-Blood-windows**. The app is not signed, so Windows may warn you.

## Build it

You need Blood 0.0.29, LLVM and the Visual Studio C++ build tools. See [Blood's Windows guide](https://github.com/anomalyco/blood/blob/v0.0.29/docs/windows-bootstrap.md).

```sh
cd blood
blood test
blood build washi.main -o washi-blood.exe
```

| Part | Where |
| --- | --- |
| The note | `main.blood` |
| Saving | `store.blood` |
| Tray icon, dragging and the pin, in C | `win/desk.c` |
| The paper picture | `art/card.py` draws `assets/card.rgba` |

Blood has no tray icon on Windows and opens a frameless window always on top, so a small C file does those parts.

The handwriting is [Gaegu](https://fonts.google.com/specimen/Gaegu), under the [SIL Open Font License](assets/OFL.txt).
