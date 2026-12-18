# Desktop

The desktop app is a Tauri 2 shell that runs the engine as a sidecar and shows the interface it serves. It adds the splash, file associations for `.fvxproj`, formvfx's own title bar on Linux and Windows (the menus only in the system menu bar on macOS), the interface size as page zoom, the AppImage's applications-menu entry, and the first-run download of an LGPL FFmpeg build when none is installed.

## Layout

| Path | What lives there |
| --- | --- |
| `src-tauri/src/main.rs` | Single instance, the splash, the sidecar start, windows and commands |
| `src-tauri/src/engine_start.rs` | Waiting for the engine's URL and window key, the start failure message |
| `src-tauri/src/packaged.rs` | Running the bundled `formvfx-engine` for command-line verbs such as `formvfx mcp` |
| `src-tauri/src/titlebar.rs`, `traffic_lights.rs` | formvfx's own title bar on Linux and Windows; the macOS window buttons' place |
| `src-tauri/src/ui_scale.rs`, `reveal.rs` | The interface size as page zoom, and showing a window only when it is ready |
| `src-tauri/src/desktop_entry.rs` | The AppImage's applications-menu entry |
| `src-tauri/src/system_wayland.rs` | The Linux AppImage uses the system's libwayland copies |
| `src-tauri/src/win_job.rs` | On Windows, a job object so the engine ends with the app |
| `src-tauri/tauri.conf.json` | Version, identifier `ai.nodemode.formvfx`, `externalBin` `binaries/formvfx-engine`, the updater (public key empty) |
| `src-tauri/capabilities/` | What the page may ask the shell for |
| `backend/formvfx_engine.py`, `setup/freeze_backend` | The frozen engine's entry and the PyInstaller freeze |
| `backend/app/ffmpeg_fetch.py`, `backend/app/ffmpeg_record.py` | The first-run FFmpeg download and the pinned release record |
| `build_app`, `build_app.bat` | The whole desktop build in one step (`--open`, `--clean`, and on macOS `--no-install`, on Linux `--install`) |

## Build locally

```bash
./formvfx install            # if not done
./formvfx install-desktop    # PyInstaller, the Tauri CLI; checks Rust and the Linux webview packages
./formvfx desktop dev        # freeze the engine if needed, then run the app
./formvfx desktop build      # bundles in src-tauri/target/release/bundle
```

On Debian or Ubuntu the shell needs `libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf`. On Windows use `formvfx.bat` with the same verbs.

## How it starts

1. The splash window appears.
2. The shell starts `formvfx-engine` with port 0; the engine picks a free port, prints its per-launch window key and its URL, and serves the built interface from inside the binary. The shell hands the key to the main window only; if the key does not arrive within 10 seconds of the URL, the shell does not open the window.
3. The shell opens the main window on that URL and closes the splash. Opening an `.fvxproj` file (or an `.ecproj` from an earlier release) passes it to the engine, which opens it.
4. Quitting the app stops the engine.

## The frozen engine

`./formvfx freeze` builds `src-tauri/binaries/formvfx-engine-[target triple]` with PyInstaller: the engine service, the compositing engine, the built interface, the agent templates and the skills, in one file. It runs `--selfcheck` after building. Freeze a release build of the engine; the development build carries about a gigabyte of debug information.

## The contract

1. The shell never edits a project; it starts the engine and hosts windows. Every edit goes through the engine.
2. The window key goes to the main window only, never to another page.
3. A new shell command needs its permission in `src-tauri/capabilities/`.
4. `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` change in every release bump ([[Releasing]]).

## Gotchas

- `cargo check` in `src-tauri/` needs `frontend/dist` and a file at `src-tauri/binaries/formvfx-engine-<target triple>`; CI makes placeholders for both.
- Update checks stay off until `plugins.updater.pubkey` holds the key matching formcompiler's `TAURI_SIGNING_PRIVATE_KEY`.
- With no FFmpeg on the computer, footage and movie renders wait for the first-run download.

## Related

[[Architecture]] · [[Getting-Started]] · [[Releasing]]
