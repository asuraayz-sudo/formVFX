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

## 5. FFmpeg on Android · _v0.82.0 (backend/app/ffmpeg_fetch.py host_triple)

The downloader knows `aarch64-linux-android` and reads the same record and address. Until formai-binaries publishes that triple the record has no entry for it and media import and export say so. Android 10 and newer refuse to run a program from an app's writable storage for apps that target API 29 or newer, so a downloaded FFmpeg cannot be started from `files/` as on a computer; the orchestrator decides where the Android FFmpeg lives (see the PR text).

## 6. Signing and versions · _v0.82.0 (app/build.gradle.kts secret, signingConfigs, versionCode)

The release key is read from `FORMAI_ANDROID_*`, then `FORMVFX_ANDROID_*`, then `FORMPDF_ANDROID_*`; without them the debug key signs, so a build needs no secret. `versionCode` is major times a million plus minor times a thousand plus patch.
