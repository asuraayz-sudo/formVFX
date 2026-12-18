# formvfx

Motion graphics and visual effects in the form family, beside formvis (images) and formcut (video). Compositions, layers, keyframes and the Graph Editor, 306 effects with WebAssembly and OpenFX plug-ins, Template Controls templates (`.mogrt` files and `.aep` projects open), text and shape animation, masks, Roto Paint, paint, puppet pins, 3D cameras and lights with extruded text, reflections and MaterialX materials, tracking with a learned face model, expressions, scripts and ScriptUI panels and a Render Queue, on macOS, Windows, Linux and in the browser, in 26 languages.

Every action in formvfx is a command with an id, so people and agents use the same tools: Claude Code, Codex, Cursor, Antigravity, Grok Build and OpenCode drive formvfx from its embedded terminal through MCP (43 tools), with skills that teach them the workflow, and the Chat panel and the Assistant panel answer without a terminal. The compositing engine is formvfx's own, written in Rust (`native/fvx-core`) and loaded by a Python FastAPI engine service; the interface is vanilla TypeScript and Vite.

**Current version:** v0.82.1 · **Stack:** Rust with PyO3 and wgpu (compositing engine), Python 3.12 and FastAPI (engine service), vanilla TypeScript and Vite (interface), Rust and Tauri 2 (desktop shell), Kotlin and Chaquopy (Android shell) · **Platforms:** macOS, Windows, Linux, web (browser from source), Android 14 or later (arm64)

## Status at a glance

| Area | State |
| --- | --- |
| Compositing engine, effects, Render Queue | Stable; Rust unit tests and the engine's pytest suites run in CI |
| Interface | Stable; a Playwright window smoke test runs in CI |
| MCP server, agent dock, Chat and command line | Stable; the skill references are checked against the engine in CI |
| Desktop app (macOS, Windows, Linux) | Released by formcompiler |
| Android app | **In testing**: first released in v0.82.0, built by formcompiler's experimental android extra; v0.82.1 is the first APK that carries FFmpeg · see [[Android]] |
| OpenFX plug-ins | Desktop only; `./formvfx plugins check` reports what loads |
| Parity with the reference compositor | Partial by design; `docs/PARITY.md` lists where formvfx trails · see [[Parity]] |
| Desktop update checks | **Off** until the updater public key in `src-tauri/tauri.conf.json` is set |

## Where to go

- New machine or new contributor: [[Getting-Started]]
- How the parts fit together: [[Architecture]]
- Using the app, the full user manual: [[User-Manual]] · [[Manual-Projects-and-Footage]] · [[Manual-Compositions-and-Layers]] · [[Manual-Animation]] · [[Manual-Text-Shapes-and-Masks]] · [[Manual-Effects-and-3D]] · [[Manual-Roto-Paint-and-Tracking]] · [[Manual-Expressions-and-Scripting]] · [[Manual-Preview-Render-and-Colour]] · [[Manual-Agents-Assistant-and-Comfy]] · [[Manual-Settings-and-Shortcuts]] · [[Manual-Android-and-Touch]] · [[Parity]]
- Subsystems: [[Compositing-Engine]] · [[Engine-Service]] · [[Interface]] · [[Agents-and-MCP]] · [[Plug-ins-Recipes-and-Python]] · [[Desktop]] · [[Android]]
- Conventions, CI and branches: [[Development-Workflow]]
- Building a release: [[Releasing]]
- Something broke: [[Troubleshooting]]

## Editing this wiki

The source of truth is the `.docs/wiki/` folder in this repository. Edit pages there on a `docs/*` branch and merge them through a pull request. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes the folder to the GitHub wiki on every push to main that touches `.docs/wiki/`, and it can be run by hand. Direct edits in the GitHub wiki UI are overwritten by the next publish, so keep every change in the repository. The GitHub wiki must have one page created by hand once before the first publish; until then the workflow stops and says so.

Changing a subsystem's contract means updating its page in the same pull request.

Formatting rule for every page: no emoji anywhere, no em dash (use an interpunct `·`, a comma, a colon or parentheses), versions written `v1.2.3` with dots, times in US Eastern.
