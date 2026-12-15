<p align="center">
  <img src="assets/app-icon/formvfx-256.png" width="128" height="128" alt="FormVFX icon">
</p>

<h1 align="center">FormVFX</h1>

<p align="center">
  <b>Motion graphics and VFX; a compositor for the Form family.</b><br>
  Compositions, keyframes, text animators, masks, tracking, 3D and a Render Queue,<br>
  with OpenFX and WebAssembly plug-ins. It runs on your own machine, and agents composite over MCP.
</p>

<p align="center">
  <img alt="version 0.82.0" src="https://img.shields.io/badge/version-0.82.0-eef0f4?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-engine-b7410e?style=flat-square&logo=rust&logoColor=white">
  <img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-Vite-3178c6?style=flat-square&logo=typescript&logoColor=white">
  <img alt="macOS, Windows, Linux" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-native-2f7bf5?style=flat-square">
  <img alt="License: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-3a3a3a?style=flat-square">
  <img alt="Status: Live - v0.82.0" src="https://img.shields.io/badge/status-Live%20--%20v0.82.0-2ea043?style=flat-square">
</p>

<p align="center">
  <a href="https://formvfx.formai.tools/"><b>Download FormVFX on formai.tools</b></a> ·
  <a href="#run-it-from-source">Run it from source</a>
</p>

<br>

<p align="center">
  <img src="docs/images/formvfx-hero.jpg" alt="FormVFX with a Launch Week composition: a LAUNCH WEEK headline over a sunset field photo, Effect Controls, Effects and Presets searching for bounce, and the timeline with a text layer and an image layer" width="100%">
  <br>
  <sub>A Launch Week title comp: text over a photo, with the Bounce In Characters animation preset in the Effects and Presets panel.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#everything-in-the-box">In the box</a> ·
  <a href="#built-for-agents">Agents</a> ·
  <a href="#under-the-hood">Under the hood</a> ·
  <a href="#download">Download</a> ·
  <a href="#run-it-from-source">Run from source</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top"><h3>Its own engine</h3>A compositing engine written in Rust, rendering on the GPU through wgpu or on the CPU, whichever is faster for the comp.</td>
    <td width="25%" valign="top"><h3>Plug-ins that load</h3>Loads OpenFX plug-ins and sandboxed WebAssembly effect plug-ins, with their on-screen handles in the viewer.</td>
    <td width="25%" valign="top"><h3>Templates open</h3>Opens <code>.mogrt</code> templates and <code>.aep</code> projects, and keeps its own <code>.fvxproj</code> projects.</td>
    <td width="25%" valign="top"><h3>Agent-ready</h3>The same commands from the interface, the command line and an MCP server, so Claude Code, Codex, Cursor, Antigravity, Grok Build and OpenCode can drive every tool.</td>
  </tr>
</table>

<br>

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/formvfx-graph-editor.webp" alt="FormVFX Graph Editor showing a scale curve with an ease on the Orb layer of the formvfx Intro composition" width="100%">
      <br><sub>The Graph Editor beside the layer stack, with the Effects and Presets list on the right.</sub>
      <h3>Keyframes and the Graph Editor</h3>
      Shape every ease on a curve, with Hold, Linear, Ease In and Ease Out one click away. The work area renders into the preview cache while you work.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/formvfx-flowchart.webp" alt="FormVFX Flowchart panel showing the Backdrop solid, its Glow and Gradient Ramp effects and the layers wired into the composition" width="100%">
      <br><sub>The Flowchart: solids, effects and layers wired into a composition.</sub>
      <h3>A node view of the comp</h3>
      Drag a link to parent a layer or set a track matte, and drag effects to reorder a stack. It is the same project, seen as a graph.
    </td>
  </tr>
</table>

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top"><h4>306 effects</h4>Keying · Color Grade · OCIO transforms · Blur and Sharpen · Distort · Particles and simulations · 3D Channel passes · Cryptomatte · 13 audio effects</td>
    <td width="33%" valign="top"><h4>Animate and build</h4>Text animators with 169 presets · Shape layers · Masks · Roto Paint · Puppet pins · 3D cameras and lights · Tracking and stabilizing · Expressions · Scripts · Render Queue · Generate with Comfy</td>
    <td width="33%" valign="top"><h4>Formats</h4>Opens: stills, image sequences, OpenEXR, PSD, PDF and .ai, Lottie, <code>.mogrt</code>, <code>.aep</code> · Saves: H.264, HEVC, AV1, ProRes 4444, WebM, GIF, PNG, TIFF, EXR, WAV · Native: <code>.fvxproj</code></td>
  </tr>
</table>

## Built for agents

Claude Code starts inside the app already connected, Codex, Cursor, Antigravity, Grok Build, OpenCode and Ollama start beside it in the terminal dock, and a program that is not on your computer has an Install button that runs its maker's installer. The command line and MCP server reach the same commands as the interface. Outside agents and the command line ask once in the app window before they change anything.

```sh
./formvfx state                 # the open project, active comp, selection and time
./formvfx exec comp.list        # list the compositions
./formvfx render --wait         # render the Render Queue and poll until it is done
./formvfx mcp                   # MCP server on stdio for Claude Code, Codex, Cursor, Antigravity, Grok Build and OpenCode
```

`.mcp.json`, `.codex/config.toml` and `.cursor/mcp.json` are already wired in this repo. See [`AGENTS.md`](AGENTS.md). The installed app answers the same way: `formvfx mcp` starts its MCP server with no window, and `formportal app-mcp formvfx` starts it for agents FormPortal connects, wherever FormPortal keeps its apps.

### Providers and the Assistant

Settings > Providers holds language model providers for the Assistant panel: OpenCode and OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, and any OpenAI-compatible address of your own with its model and key. Keys are kept in the system keychain, or on a device without one (Android, some Linux desktops) in an encrypted key file in FormVFX's data folder that only your account can read, and are sent only to the provider's own address. The Assistant is off until you turn it on there; it then changes the open project through FormVFX's own commands, one undo step each.

### Menus and the titlebar

On Linux and Windows FormVFX draws one titlebar: the menus, the project name, its tools and the window buttons. On Linux, Settings > Interface > Window > Use the desktop's titlebar brings back your desktop's own bar, with FormVFX's menus in the row under it. On macOS the menus live only in the menu bar at the top of the screen.

## Android

FormVFX runs on Android 14 or newer (64-bit Arm): tablets, Samsung DeX, Chromebooks and phones. It is the same window and the same engine, with FormVFX's compositing engine built for Android; a wide window with a mouse gets the desktop layout, tablets and phones get touch-sized controls. The Assistant works there with any provider, an Ollama server on another computer included, and Claude Code, Codex, OpenCode and Grok Build start in Termux when Termux has them. FFmpeg ships inside the APK from formai-binaries' Android build; Cursor, Antigravity, OpenFX plug-ins and the MCP server for outside agents stay on the desktop. Build it with `setup/build_android` (see [`android/README.md`](android/README.md)); the APK is `release-dist/formvfx-<version>-android-arm64.apk`.

## Extensions

FormVFX loads Form extensions (API 1): FormPortal installs them, form.ext makes them and runs them in the app while you work on them. The Extensions menu lists their commands, the Extensions panel shows each one with its source, permissions and state, and their panels dock beside FormVFX's own. Each runs in a sandboxed frame and changes the project only through FormVFX's commands, as one undo step, after you allow it once. Effect plug-ins, scripts and HTML panels keep working beside them. See [`docs/EXTENSIONS.md`](docs/EXTENSIONS.md).

## Under the hood

Version 0.82.0 · Apache-2.0 · compositing engine: FormVFX's own, in Rust (`native/fvx-core`)

- **Engine:** `native/fvx-core` is the compositing engine, Rust with PyO3, loaded by the engine service as the `fvx_core` extension.
- **Service:** a FastAPI engine service in `backend`, with the MCP server and the embedded terminal.
- **Interface:** TypeScript and Vite in `frontend`, in 26 languages, with a Tauri 2 desktop shell in `src-tauri`.
- **Generate with Comfy:** a panel and four agent tools send a layer to a ComfyUI server you run, through the Comfy-FormBridge-Suite pack, and bring the result back as footage layers above it; the engine service does the network work, and nothing leaves your machine except to the address you set.
- **Color:** 8, 16 and 32-bit projects with colour management, OCIO and ACES.
- **Tested:** backend and desktop-shell test suites under `backend/tests` and `frontend/tests`.

## Download

| Platform | Download | Release |
|---|---|---|
| macOS | [Download FormVFX for macOS](https://formai.tools/get/formvfx/macos) | [FormVFX releases](https://github.com/nodemode-dev/formvfx/releases) |
| Windows | [Download FormVFX for Windows](https://formai.tools/get/formvfx/windows) | [FormVFX releases](https://github.com/nodemode-dev/formvfx/releases) |
| Linux | [Download FormVFX for Linux](https://formai.tools/get/formvfx/linux) | [FormVFX releases](https://github.com/nodemode-dev/formvfx/releases) |

All FormVFX builds are compiled by [FormCompiler](https://github.com/nodemode-dev/formcompiler) and released on this repository's Releases page; this repo holds the source.

## Demo

Open [`demo/index.html`](demo/index.html) in a browser, no install and no network. It opens on Coastline, a title sequence over real footage with a keyed gull, a video-filled title and a graded finish; composite your own image or video with keyframes, effects, mattes and masks, read the scopes, and render PNG, GIF, WebM or a PNG sequence. It runs a compact TypeScript compositor under the app's own interface, not the Rust engine. See [`demo/README.md`](demo/README.md).

Two more demos show other sides of the app, each opened the same way:

- [`demos/keying/index.html`](demos/keying/index.html): keying, masking and tracking. Key a green-screen phone with Keylight and spill suppression, draw and animate a Mask Path, track a point to lock a graphic and stabilize a handheld shot.
- [`demos/motion/index.html`](demos/motion/index.html): motion design. A title sequence with text animators, animated shapes, expressions, Template Controls, 3D cards and a camera move, rendered from the Render Queue.

## Run it from source

Prefer it in your browser, or want to contribute? Run the web UI straight from this repo.

**Requires:** Node 20.19+ or 22.12+, Python 3.12+, and Rust 1.95 or newer for the compositing engine.

```sh
git clone git@github.com:nodemode-dev/formvfx.git
cd formvfx
./formvfx doctor    # checks Node, Python, the Rust version and the ports
./formvfx install   # engine venv, the Rust engine (the first build takes a few minutes), interface packages
./formvfx           # engine on 127.0.0.1:8250, web UI at http://localhost:5250
```

`./formvfx desktop dev` opens the desktop window instead.

On Windows use `formvfx.bat install` then `formvfx.bat`. The interface is on port 5250 and the engine on 8250; `FORMVFX_GPU=0` keeps rendering on the CPU.

> [!IMPORTANT]
> **Status:** live. FormVFX is built and released for macOS, Windows and Linux. [`docs/PARITY.md`](docs/PARITY.md) lists where FormVFX trails the reference compositor and what it does not do yet.

**Contributing:** branch from `main`, keep changes to source here, and leave packaging and releases to FormCompiler. See [`.docs/BRANCHING.md`](.docs/BRANCHING.md) and [`AGENTS.md`](AGENTS.md).

## Repository

| Path | What it is |
|---|---|
| `native/`, `backend/`, `frontend/` | the Rust engine, the FastAPI engine service and the Vite interface |
| `src-tauri/`, `presets/`, `docs/` | the desktop shell, text animation presets, [manual](docs/MANUAL.md) and [plug-in guide](docs/PLUGINS.md) |

Docs: [`.docs/wiki`](.docs/wiki) · Agents: [`CLAUDE.md`](CLAUDE.md), [`AGENTS.md`](AGENTS.md) · Contributing: [`.docs/BRANCHING.md`](.docs/BRANCHING.md)

<br>

---

## Maintainers

| Maintainer | Role |
|---|---|
| [@nodemode-ai](https://github.com/nodemode-ai) | Owner |
| [@gbarnai](https://github.com/gbarnai) | Co-owner |

Code owners are set in [`.github/CODEOWNERS`](.github/CODEOWNERS).

## License

FormVFX is licensed under the Apache License 2.0 ([`LICENSE`](LICENSE), SPDX `Apache-2.0`). Copyright 2026 NodeAgentc, Inc. Third-party notices: [`NOTICE.md`](NOTICE.md) (what each component is and why) and [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) (their full licence texts).

<sub>Product names that people may associate with the file formats FormVFX reads are trademarks of their respective owners. FormVFX is an independent project and is not affiliated with or endorsed by them. See `NOTICE.md`.</sub>
