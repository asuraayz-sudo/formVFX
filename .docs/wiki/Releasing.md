# Releasing

formvfx builds nothing for release in this repository. formcompiler (`nodemode-dev/formcompiler`) builds, signs and drafts every release from its registry entry for formvfx, and its publishing pipeline feeds the catalogue and the download store at formai.tools. This repository's job is to land a version bump on main with CI green.

## The steps

1. **The work.** Land the work branches through pull requests, each merged with a merge commit.
2. **The release commit.** The last commit of the series is `chore(release): X.Y.Z`. It changes every version site at once and adds the release's section to `CHANGELOG.md`. Nothing lands after it in the same series.
3. **The pull request.** The owner's `fpush` (or `formpr`) signs the commits, opens the pull request and merges it with a merge commit when CI passes. Never squash.
4. **The build.** The owner runs `formai-build`. It offers formvfx when the version on main is new, and after the owner confirms it creates or moves `compile_vX.Y.Z` to main's head and starts formcompiler's release. Nobody creates or pushes a `compile_v*` branch by hand. formcompiler's watch also runs every hour.
5. **The gate and the builds.** formcompiler waits for `ci.yml` to pass on that exact commit and checks the branch name against the version in `src-tauri/tauri.conf.json`. It then builds the desktop bundles for macOS, Linux and Windows, and the experimental Android extra (`setup/build_android "$FORMCOMPILER_VERSION"`, see [[Android]]); an experimental extra that fails does not block the release.
6. **Publish.** formcompiler drafts the release `vX.Y.Z`; the owner reviews it and publishes it.

Signing identities (Apple Developer ID, Windows code signing, the Tauri updater key, the Android release key `FORMAI_ANDROID_*`) live only in formcompiler, never here. Update checks in the app stay off until `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` holds the matching public key.

## Version sites

The v0.82.1 release commit (`git show --stat ac2bfdb`) changed these, and every release changes the same set:

| File | What changes |
| --- | --- |
| `src-tauri/tauri.conf.json` | `version` (formcompiler reads the version here) |
| `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | The shell crate |
| `native/fvx-core/Cargo.toml`, `native/fvx-core/Cargo.lock`, `native/fvx-core/pyproject.toml` | The compositing engine |
| `frontend/package.json`, `frontend/package-lock.json` | `version` |
| `frontend/src/version.ts` | `VERSION` (the launcher's banner reads it) |
| `backend/app/__init__.py` | The engine service's version |
| `README.md` | The version badge, the `Status: Live - vX.Y.Z` badge and the Version line |
| `CHANGELOG.md` | The release's section |

## The CHANGELOG

`CHANGELOG.md` has one section per version, newest first, with the issues it closes, then Added, Changed and Fixed, written for the people who use the app.

## Before the release commit

CI checks most of it ([[Development-Workflow]]). Also run `./formvfx counts --check` and a throttled pass through any changed UI, and freeze a release build once with `./formvfx freeze` if the engine's packaging changed.

## Related

[[Development-Workflow]] · [[Desktop]] · [[Android]]
