---
name: android
description: FormVFX for Android. Use for the Kotlin and Chaquopy shell in android/, setup/build_android, setup/android_wheels.py (the compositing engine and pydantic-core built for aarch64-linux-android), backend/formvfx_android.py, the form factor the window reads (window.__FORM_PLATFORM__, frontend/src/ui/platform.ts), FFmpeg on Android, and what stays desktop only.
---

# android

## The shell

- `android/` is FormPDF's layout with FormVFX's names: `MainActivity` (WebView, window key and `__FORM_PLATFORM__` at document start, opening projects, sharing renders), `Engine` (starts Python once per process), `Files`, `FormvfxApp`. AGP 8.13.2, Kotlin 2.2.21, Chaquopy 17.2.0, Gradle 8.14.3, Python 3.13, minSdk 34, targetSdk 35, `arm64-v8a`, `applicationId ai.nodemode.formvfx`.
- `backend/formvfx_android.py` sets `FORMVFX_DATA_DIR` to `files/Formvfx`, checks that `fvx_core` loads (else it raises with "not available on Android on this device" and the reason) and serves uvicorn on a free loopback port in a thread.
- Signing: `FORMAI_ANDROID_KEYSTORE`, `_KEYSTORE_PASSWORD`, `_KEY_ALIAS`, `_KEY_PASSWORD`; `FORMVFX_ANDROID_*` and `FORMPDF_ANDROID_*` are read too; the debug key otherwise.

## Build

```bash
export ANDROID_SDK_ROOT=/opt/android NDK_HOME=/opt/android/ndk/28.2.13676358
setup/build_android 0.82.0     # release-dist/formvfx-0.82.0-android-arm64.apk
```

`setup/android_wheels.py` builds `native/fvx-core` with maturin for `aarch64-linux-android` (abi3, linked to Chaquopy's `libpython3.13.so`) and pydantic-core at its pinned version into `android/staged/wheels`; Gradle's pip installs `backend/requirements_android.txt` from there. `staged/` is never committed.

## Rules

- The window decides layout from `data-form` (`desktop`, `tablet`, `phone`) and `data-form-keyboard` on the root, set before the first paint; change density through the control height tokens, never per panel.
- Rendering: the engine renders through wgpu (Vulkan, then OpenGL ES) or its CPU renderer; the WebView needs neither WebGPU nor WebGL.
- Desktop only: terminal agents in the dock (Android lists none), OpenFX plug-ins, the MCP server for outside agents. The Assistant panel with a provider works on Android.
- FFmpeg: `backend/app/ffmpeg_fetch.py` knows `aarch64-linux-android`; the record has no entry for it until formai-binaries publishes one, and Android does not run programs from an app's writable storage, so where the Android FFmpeg lives is still open.
