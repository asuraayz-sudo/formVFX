# android HASHOUT_LOG

Living log for the Android shell, _v0.82.0. The Kotlin carries no comments; the reasons live here, anchored by file and symbol.

## Org navi map

```
settings.gradle.kts, build.gradle.kts   one app module; AGP 8.13.2, Kotlin 2.2.21, Chaquopy 17.2.0, Gradle 8.14.3
app/build.gradle.kts                    version from src-tauri/tauri.conf.json or -PformvfxVersion, minSdk 34, arm64-v8a, signing, chaquopy
app/src/main/AndroidManifest.xml        one activity, project VIEW filter, FileProvider for Formvfx/, loopback-only cleartext
app/src/main/java/ai/nodemode/formvfx/  FormvfxApp (owns Engine), Engine, MainActivity (WebView, platform, share bridge), Files
staged/                                 written by setup/build_android, never committed: python sources, wheels, venv, site
```

## 1. FormPDF's shell, with FormVFX's engine · _v0.82.0, logged 2026-12-15 (the whole folder) · closes #59

kind: feat · logged: v0.82.0 · 2026-12-15

The sprint's contract C5 copies FormPDF's Android layout and changes names, the engine entry and the file types. FormVFX is group A: Python engine through Chaquopy. The difference from FormPDF is the native compositing engine: `setup/android_wheels.py` builds `native/fvx-core` with maturin for `aarch64-linux-android` (abi3, linked to Chaquopy's `libpython3.13.so`, as PyO3 requires on Android) next to pydantic-core, and Gradle's pip installs both from `staged/wheels`. When the engine module cannot load, `formvfx_android.start` raises with the reason and the app shows "not available on Android on this device" in plain words instead of a window that cannot render.

## 2. Rendering on Android (W7) · _v0.82.0 (fvx-core GPU path; viewer)

The window draws frames the engine renders, so the WebView needs neither WebGPU nor WebGL. The engine's GPU path is wgpu, which on Android picks Vulkan and falls back to OpenGL ES; when neither gives an adapter the engine's own CPU renderer draws, as on a computer without a GPU. Preferences, Performance shows which one is in use.

## 3. Form factor at document start · _v0.82.0 (MainActivity.platform, onConfigurationChanged; frontend ui/platform.ts)

`window.__FORM_PLATFORM__` is set with the window key by a start-of-document script, so the first paint already has the right density: `data-form` on the root switches the control height tokens to touch sizes on tablet and phone. A resize on DeX or ChromeOS, a rotation or a keyboard plugged in sends the new value and a `form-platform` event without reloading. Without a physical keyboard the menu bar row hides and the command search button in the titlebar is the overflow; with a keyboard on a wide window the menu bar shows.

## 4. Files · _v0.82.0 (MainActivity.take, Bridge.share; Files)

A project opened from another app is copied into `Formvfx/Inbox` and handed to the window as `?open=` or `__formvfxOpen`. A finished render is shared through a FileProvider address limited to the app's `Formvfx` folder; the bridge checks the WebView is on the engine's origin and the path is inside that folder first.

## 5. FFmpeg on Android · _v0.82.0 (setup/android_binaries.py; formvfx_android._programs; AndroidManifest extractNativeLibs; app/build.gradle.kts jniLibs)

Android 10 and newer refuse to run a program from an app's writable storage for apps that target API 29 or newer, so the desktop's first-run download cannot work there (the orchestrator's C5 decision 1). `setup/android_binaries.py` fetches formai-binaries' `aarch64-linux-android` release at build time, checks every file against `backend/app/ffmpeg_record.py` and stages `libffmpeg.so` and `libffprobe.so` in `staged/jniLibs`, with every library of the release's `lib-aarch64-linux-android/` under its own name (the Android build is `--enable-shared`, and the programs find the libraries flat in `nativeLibraryDir`; a library the record does not list stops the build); `extractNativeLibs="true"` and legacy packaging put them on disk in `nativeLibraryDir`, and `formvfx_android` points `FORMVFX_FFMPEG` and `FORMVFX_FFPROBE` at them. With no Android release the build stops unless `FORMAI_ANDROID_ALLOW_MISSING_BINARIES=1`; the engine's movie formats then say they are not in this Android build. The run-time downloader returns at once on Android. The release's LGPL text and notices go into the APK's notices with the source address.

## 8. Engine discovery for other Form apps · _v0.82.0 (EngineProvider.kt; AndroidManifest permission and provider; Engine.whenReady)

Contract C9: `EngineProvider.kt` is copied unchanged from `/home/claude/sprint/shared/` except the package line, with the manifest changes in the shared `CHANGES.md`: no permission elements (two Form apps declaring the same permission would make the second install fail), and the exported provider answers only callers signed with the same key. Once the engine serves, `Engine` publishes its address, window key and `/mcp` path. `EngineProvider.clear()` runs when the start fails, when `Engine.watch` sees the engine thread end (`formvfx_android.alive`, every two seconds on the engine's worker) and in `Engine.stop`, so the provider never answers for a dead engine. The new `Termux.kt` quotes environment values in single quotes, so `FORMVFX_URL` reaches the agent literally, and calls back on the main thread.

## 7. Termux · _v0.82.0 (Termux.kt, MainActivity Bridge.termuxState, termuxAllow, termuxStart; frontend ui/termux.ts, app.ts androidAgents)

`Termux.kt` is the suite's shared bridge, copied unchanged from `/home/claude/sprint/shared/Termux.kt` except the package line. It asks Termux, in the background through `RUN_COMMAND` with a pending intent for the result, which of `claude`, `codex`, `opencode` and `grok` answer `command -v`; the Agent menu lists only those, and otherwise the two setup steps (the permission, which the first step requests, and `allow-external-apps`). A probe Termux does not answer within eight seconds counts as the second step missing. An agent starts in a Termux session with `FORMVFX_URL` set to the engine's address.

## 6. Signing and versions · _v0.82.0 (app/build.gradle.kts secret, signingConfigs, versionCode)

The release key is read from `FORMAI_ANDROID_*`, then `FORMVFX_ANDROID_*`, then `FORMPDF_ANDROID_*`; without them the debug key signs, so a build needs no secret. `versionCode` is major times a million plus minor times a thousand plus patch.
