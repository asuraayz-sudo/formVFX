# FormVFX for Android

FormVFX on Android tablets, Samsung DeX, Chromebooks and other large-screen Android devices, and on phones. It is the same window and the same engine as the desktop app: FormVFX's own compositing engine (`native/fvx-core`) is built for `aarch64-linux-android` and runs inside the app.

## How it works

| Part | What it is |
| --- | --- |
| Engine | `backend/` unchanged, run inside the app by Chaquopy (Python 3.13). `backend/formvfx_android.py` starts it on `127.0.0.1` at a free port, in a thread of the app's own process. |
| Compositing engine | `native/fvx-core` built by `setup/android_wheels.py` as a Python extension for `aarch64-linux-android` against Chaquopy's `libpython3.13.so`. It renders on the GPU through Vulkan or OpenGL ES where the device offers them, and on the CPU otherwise. |
| Window | `frontend/dist`, served by the engine and shown in an Android WebView. |
| Form factor | The app sets `window.__FORM_PLATFORM__ = {os: "android", form, keyboard}` at document start: `desktop` on a window at least 1024dp wide with a mouse or touchpad, `tablet` at 600dp, `phone` below. Tablet and phone get touch-sized controls; the desktop form gets the desktop layout. |
| Window key | Given only to pages from the engine's own address, as the desktop shell does. |
| Shell | `app/src/main/java/ai/nodemode/formvfx/`: `MainActivity` (the WebView, opening files, sharing renders), `Engine` (starts Python once per process), `Files`. |

The engine's data lives in the app's private storage (`files/Formvfx`), with the same folders as `~/Formvfx` on a computer; renders go to `files/Formvfx/Renders`, and the output name in the Render Queue shares a finished render.

## Agents through Termux

The Agent button lists Claude Code, Codex, OpenCode and Grok Build only when Termux reports them on its PATH, and starts them in a Termux session (`Termux.kt`, the suite's shared bridge). Without Termux, without the "Run commands in Termux environment" permission or without `allow-external-apps=true` in `~/.termux/termux.properties`, it shows those two steps instead. The Assistant panel works on Android with any provider from Preferences, Providers, an Ollama server on another computer included.

## Programs inside the APK

FFmpeg and ffprobe ship as separate programs in `jniLibs/arm64-v8a` (`libffmpeg.so`, `libffprobe.so`, with FFmpeg's shared libraries beside them under their own names), because Android runs programs only from an app's native library folder. `setup/build_android` takes them from formai-binaries' `aarch64-linux-android` release and checks them against `backend/app/ffmpeg_record.py`, which names release 7.1.5-3; with a record that has no Android files the build stops, unless `FORMAI_ANDROID_ALLOW_MISSING_BINARIES=1`, and then movie formats say they are not in this build.

## What stays on the desktop

- Cursor, Antigravity and the MCP server for outside agents.
- OpenFX plug-ins, which are desktop libraries.

## Build

```bash
setup/build_android 0.82.0
```

It needs Java 17 or newer, the Android SDK (`ANDROID_SDK_ROOT`), Node 22, Python 3.13 as `python3.13` and Rust with the `aarch64-linux-android` target; it installs NDK 28.2 unless `NDK_HOME` names one. The result is `release-dist/formvfx-<version>-android-arm64.apk`, signed with the release key when the `FORMAI_ANDROID_KEY*` variables named in the script are set and with Android's debug key otherwise.

## Requirements

- Android 14 (API 34) or newer, 64-bit Arm (`arm64-v8a`).
- Android System WebView recent enough to run start-of-document scripts. An older one gets a message asking to update it.
