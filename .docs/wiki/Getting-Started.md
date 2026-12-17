# Getting Started

## Download the app

The desktop app for macOS, Windows and Linux is built and released by formcompiler; download it from [formvfx.formai.tools](https://formvfx.formai.tools/) or install it with FormPortal. The Android app is the release file `formvfx-<version>-android-arm64.apk`: it installs on Android 14 or later, on 64-bit Arm devices only (see [[Android]]).

## Requirements to run from source

Node 20.19+ or 22.12+, Python 3.12+, Rust 1.95+ (`https://rustup.rs`). `./formvfx doctor` (or `formvfx.bat doctor`) checks them and the ports.

## Install and run

macOS and Linux:

```bash
./formvfx install    # engine venv, the Rust compositing engine, interface packages
./formvfx            # engine on 127.0.0.1:8250, interface on http://localhost:5250
```

Windows: `formvfx.bat install`, then `formvfx.bat`; the other verbs below work the same after `formvfx.bat`, except `claude`. One-click installers: `formvfx_oc_install` and `formvfx_oc_install.bat`.

The first install compiles the compositing engine (`native/fvx-core`) in release mode and takes a few minutes. `./formvfx install-native --dev` rebuilds it quickly while developing.

## Commands

| Command | What it does |
| --- | --- |
| `./formvfx` or `./formvfx boot` | engine and interface together |
| `./formvfx backend`, `./formvfx frontend` | one half only |
| `./formvfx install [--dev]`, `./formvfx install-native [--dev]` | install everything, or rebuild only the compositing engine |
| `./formvfx build`, `./formvfx serve` | build the interface, serve it from the engine on 127.0.0.1:8250 |
| `./formvfx install-desktop`, `./formvfx freeze`, `./formvfx desktop dev`, `./formvfx desktop build` | the desktop app ([[Desktop]]) |
| `./formvfx exec`, `batch`, `commands`, `describe`, `state`, `frame`, `render` | drive the running app from a terminal ([[Agents-and-MCP]]) |
| `./formvfx extensions`, `./formvfx extension ID COMMAND`, `./formvfx plugins check` | Form extensions and OpenFX plug-ins |
| `./formvfx claude`, `./formvfx mcp`, `./formvfx agents install`, `sync`, `status` | agents |
| `./formvfx counts [--check]`, `./formvfx presets [--check]` | the README's code sizes, the text animation preset library |
| `./formvfx doctor`, `./formvfx clean [--all]` | checks, cleanup |
| `./build_app` (Windows `build_app.bat`) | the desktop app from a fresh checkout in one step |
| `setup/build_android [VERSION]` | the Android APK (a bash script with no Windows launcher) |

Projects save as `.fvxproj`; `.ecproj` projects from earlier formvfx releases open as imports. Video and audio footage and movie renders use FFmpeg: an installed one is used, and the desktop app downloads its own LGPL build on first run when none is found.

## First composition

1. Open http://localhost:5250. The start screen offers New Composition, Open Project, Import and the demo project.
2. New Composition asks for the size, frame rate and duration.
3. Add layers from Layer > New or the toolbar: the rectangle and ellipse tools draw shape layers, the type tool makes text.
4. Select a layer and press P (position), S (scale), R (rotation), T (opacity) or A (anchor); click the stopwatch to start keyframes; move the time indicator and change the value to add another key.
5. Space plays a RAM preview with audio.
6. Composition > Add to Render Queue, then Render in the Render Queue panel.

Cmd or Ctrl+K searches every command and effect.

## Workspaces

The title bar's workspace menu switches between Default, Animation, Effects, Text, Motion Tracking, Agent and Minimal. Drag a panel tab onto another group to move it; the backtick key maximises the focused panel and restores it again. Window > Workspace has the same list, and Window > Panels opens any panel.

## Language

Settings > Interface > Language switches the whole interface, effect names included, between 26 languages; English is the default.

The [[User-Manual]] goes through the rest of the application area by area; [[Architecture]] explains how the parts fit.
