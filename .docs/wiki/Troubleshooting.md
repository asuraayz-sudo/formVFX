# Troubleshooting

Real failure modes, taken from the CHANGELOG, the HASHOUT logs and the README, each with its fix.

## Running from source

| Symptom | Cause and fix |
| --- | --- |
| `./formvfx install` stops at the compositing engine | Rust 1.95 or newer is needed; `./formvfx doctor` checks it. The first release build takes a few minutes. |
| A change in `native/fvx-core` does not show up | The engine in the venv is the last build. Run `./formvfx install-native` (or `--dev` for a fast build while developing) and restart the engine. |
| Port in use | Something holds 8250 or 5250. Stop it, or set `FORMVFX_PORT` for the engine. |
| `npm audit` fails in CI | A dev dependency has an advisory. Move the exact pin to a fixed release and keep the lockfile npm's own output. |
| `./formvfx agents sync --check` fails in CI | Commands, effects or tools changed without a sync. Run `./formvfx agents sync` and commit the references and `agents/manifest.json`. |
| `setup/lint_text.py` fails | An em dash in markdown or a pictograph somewhere; replace it. |

## Agents

| Symptom | Cause and fix |
| --- | --- |
| An outside agent's change is refused | No formvfx window is open to ask, or `FORMVFX_AGENTS=deny` is set. Open formvfx, or start the agent from a dock button. |
| The command line's `exec` or `render` fails | They count as an outside agent and need the window open and the question answered once. |
| FormPortal's `formportal app-mcp formvfx` found nothing to start | Fixed in v0.82.0: the installed app answers `formvfx mcp` with no window. Update. |
| Windows: Claude Code or Chat do not start | Fixed when `claude` is a batch file: update to a current release. |

## Desktop

| Symptom | Cause and fix |
| --- | --- |
| Linux AppImage crashes at start on Wayland | The shell uses the system's Wayland libraries; `FORMVFX_BUNDLED_WAYLAND=1` keeps the bundled ones only for testing. |
| macOS frozen engine `--selfcheck` exited 255 | The bundled `python` folder clashed with `Python` on a case-insensitive disk; it ships as `formvfx_python` since the fix. Do not rename it back. |
| Footage or movie renders do not work | FFmpeg is missing. An installed one is used; otherwise the desktop app downloads its own LGPL build on first run. |
| The desktop build is about a gigabyte larger than expected | The engine was frozen from a dev build. Run `./formvfx install-native` (release) before `./formvfx freeze`. |

## Plug-ins

| Symptom | Cause and fix |
| --- | --- |
| An OpenFX plug-in crashes or hangs | Bundles are probed in a separate process with a time limit; a failing one is listed with its reason and skipped. Run `./formvfx plugins check [PLUGIN]` to see why. |
| A plug-in refuses to load with status 4 | It needs a host feature formvfx does not provide, such as OpenGL rendering. |
| A plug-in built for another host's SDK does not load | Only WebAssembly and OpenFX plug-ins load. |

## Android

| Symptom | Cause and fix |
| --- | --- |
| Movies and audio do not work on Android | The APK has no FFmpeg; v0.82.1 is the first build that carries it. Update. |
| The app says formvfx is "not available on Android on this device" | The compositing engine module could not load; the message gives the reason. |
| The Agent button shows setup steps instead of agents | Install Termux, allow "Run commands in Termux environment", and set `allow-external-apps=true` in `~/.termux/termux.properties`. |
| An older WebView shows a message instead of the window | Update Android System WebView. |

## Related

[[Getting-Started]] · [[Agents-and-MCP]] · [[Desktop]] · [[Android]]
