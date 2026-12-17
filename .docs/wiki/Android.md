# Android

FormVFX for Android is the same window and the same engine as the desktop app in a Kotlin shell built the way FormPDF's is. Chaquopy (Python 3.13) runs the engine service (`backend/`, started by `backend/formvfx_android.py` on `127.0.0.1` at a free port, in a thread of the app's process), and formvfx's own compositing engine (`native/fvx-core`) is built for `aarch64-linux-android` and loaded by it. An Android WebView shows the window. It needs Android 14 (API 34) or later on a 64-bit Arm device (`arm64-v8a`), and a WebView recent enough to run start-of-document scripts. The app is **in testing**: it first shipped in v0.82.0, and v0.82.1 is the first APK that carries FFmpeg.

## Layout

| Path | What lives there |
| --- | --- |
| `android/app/src/main/java/ai/nodemode/formvfx/MainActivity.kt` | The WebView, the form factor, opening files, sharing renders, the Termux bridge calls |
| `android/app/src/main/java/ai/nodemode/formvfx/Engine.kt` | Starting Python once per process and watching the engine |
| `android/app/src/main/java/ai/nodemode/formvfx/EngineProvider.kt` | Publishes the engine's address, key and `/mcp` path to other Form apps signed with the same key |
| `android/app/src/main/java/ai/nodemode/formvfx/Files.kt` | The app's `Formvfx` folder and the Inbox for opened files |
| `android/app/src/main/java/ai/nodemode/formvfx/Secrets.kt` | The Android Keystore key that seals provider keys |
| `android/app/src/main/java/ai/nodemode/formvfx/Termux.kt` | The suite's shared Termux bridge |
| `android/README.md`, `android/HASHOUT_LOG.md` | What the shell does and why |
| `backend/formvfx_android.py`, `backend/requirements_android.txt` | The engine's Android entry and packages |
| `setup/build_android` | The APK build |
| `setup/android_wheels.py` | Builds `fvx_core` (abi3, linked to Chaquopy's `libpython3.13.so`) and pydantic-core with maturin |
| `setup/android_binaries.py` | Fetches FFmpeg and ffprobe from formai-binaries' `aarch64-linux-android` release and checks them against `backend/app/ffmpeg_record.py` |
| `frontend/src/ui/platform.ts`, `frontend/src/ui/termux.ts` | The window side: form factor and the Termux agent list |

## How the APK is built

`setup/build_android [VERSION]` writes `release-dist/formvfx-VERSION-android-arm64.apk`; VERSION defaults to the one in `src-tauri/tauri.conf.json`. It needs Java 17 or newer, the Android SDK (`ANDROID_SDK_ROOT` or `ANDROID_HOME`), Node 22, Python 3.13 as `python3.13` and Rust with the `aarch64-linux-android` target; it installs NDK 28.2 unless `NDK_HOME` names one. FFmpeg and ffprobe ship as `libffmpeg.so` and `libffprobe.so` in `jniLibs/arm64-v8a`, with FFmpeg's shared libraries beside them, because Android runs programs only from an app's native library folder. With no Android FFmpeg release the build stops, unless `FORMAI_ANDROID_ALLOW_MISSING_BINARIES=1`, and then movie formats say they are not in this build.

The APK is signed with the family release key when `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS` and `FORMAI_ANDROID_KEY_PASSWORD` are set, and with the debug key otherwise. `versionCode` is major times a million plus minor times a thousand plus patch. For releases, formcompiler's experimental `android` extra runs `setup/build_android "$FORMCOMPILER_VERSION"`; its failure does not block the desktop release.

## What works and what does not

| Works on Android | Desktop only |
| --- | --- |
| The full window and engine, rendering on the GPU through Vulkan or OpenGL ES, or on the CPU | Cursor, Antigravity and the MCP server for outside agents |
| FFmpeg footage and movie renders (from v0.82.1) | OpenFX plug-ins |
| The Assistant panel with any provider, an Ollama server on another computer included | Terminal tabs in the dock |
| Claude Code, Codex, OpenCode and Grok Build started in Termux | |

The window takes the desktop layout on a window at least 1024dp wide with a mouse or touchpad, touch-sized controls on tablets (600dp) and phones, and the full menu row on every size. A resize on DeX or ChromeOS, a rotation or a keyboard plugged in updates it without a reload.

## Files and saving

The engine's data lives in the app's private storage (`files/Formvfx`), with the same folders as `~/Formvfx` on a computer. A project opened from another app is copied into `Formvfx/Inbox` and opened. The window's Open and Import use Android's document picker (`ACTION_OPEN_DOCUMENT`). Renders are written to `files/Formvfx/Renders`; tapping a finished render's name in the Render Queue shares it through Android's share sheet (`ACTION_SEND` with a FileProvider address limited to the `Formvfx` folder). formvfx's Android shell does not use `ACTION_CREATE_DOCUMENT`: there is no Save As to a folder of the person's choosing outside the share sheet in v0.82.1.

## Termux

The Agent button lists Claude Code, Codex, OpenCode and Grok Build only when Termux reports them on its PATH, and starts them in a Termux session with `FORMVFX_URL` set to the engine. Without Termux, without the "Run commands in Termux environment" permission, or without `allow-external-apps=true` in `~/.termux/termux.properties`, it shows those setup steps instead. A probe Termux does not answer within eight seconds counts as the second step missing.

## Related

[[Desktop]] · [[Agents-and-MCP]] · [[Releasing]]
