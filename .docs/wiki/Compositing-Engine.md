# Compositing Engine

`native/fvx-core` is formvfx's own compositing engine, written in Rust and built with maturin into the `fvx_core` Python extension that the engine service loads (`backend/app/native.py`). It owns the project model, every command, undo, rendering on the GPU (wgpu) or the CPU, effects, expressions, tracking and file formats. The Python service only queues calls to it on one thread; the interface only shows what it reports. [[Architecture]] describes each area of the engine in detail; this page is the contract for changing it.

## Layout

| Path | What lives there |
| --- | --- |
| `native/fvx-core/src/lib.rs`, `native/fvx-core/src/py.rs` | The crate root and the PyO3 `Engine` class (behind the default `python` feature) |
| `native/fvx-core/src/model/` | Project, properties, keyframes, modifiers, paths and values |
| `native/fvx-core/src/engine/registry.rs` | The command registry |
| `native/fvx-core/src/engine/cmd/` | One module per command family (`layer.rs`, `keys.rs`, `effect.rs`, `text.rs`, `track.rs`, `aep.rs`, `recipe.rs` and the rest) |
| `native/fvx-core/src/engine/state.rs`, `jobs.rs`, `rq.rs`, `export.rs` | Engine state and UI snapshot, background jobs, the Render Queue, export |
| `native/fvx-core/src/render/` | The compositor: `comp.rs`, `gpu.rs` and `gpu.wgsl`, blending, text, 3D, tracking, roto, colour and the file readers |
| `native/fvx-core/src/effects/` | The 306 effects, WebAssembly plug-ins (`plugin.rs`) and OpenFX (`ofx.rs`, `ofxgl.rs`), recipes (`recipe.rs`, `recipes.json`) |
| `native/fvx-core/src/expr/` | The expression language interpreter and ScriptUI |
| `native/fvx-core/HASHOUT_LOG.md` | Why the engine is the way it is, by file and symbol |
| `setup/build_native` | `./formvfx install-native [--dev]`: `maturin develop` into the engine's venv, then prints the command and effect counts |
| `setup/android_wheels.py` | Builds the same crate for `aarch64-linux-android` |

## How it works

A command is an id with JSON parameters, registered once and reachable from every surface. Undo works by project snapshots; repeated drags and typing merge into one step, and `engine.batch` runs several commands as one step with `$N.key` references between them. Gestures give one-step drags. Rendering picks GPU or CPU per composition by measuring which is faster; both match to 1 of 255. A GPU probe runs in a child process at start (`formvfx_engine.py --gpu-probe`, cached in `gpu-probe.json` per engine version), so a broken driver costs the GPU, never the engine. Analyses (tracking, scene detection) run on a background thread against a snapshot and land as one undo step.

## The contract

1. Every capability is a registered command with a JSON schema. The interface, the MCP tools, the command line and scripts reach it only through the registry, so a feature without a command does not exist for agents.
2. A command that changes the project must be undoable as one step.
3. After adding or changing commands, effects or property paths, run `./formvfx agents sync`; CI fails on drift between the engine and the skill references.
4. The CPU and GPU paths must give the same picture; a GPU-only feature needs a CPU fallback.
5. Rendering releases the Python lock; never call back into Python from a render.

## Gotchas

- `./formvfx install-native --dev` builds fast but the result is large and slow; freeze a release build for the desktop app.
- `cargo test --locked --no-default-features --lib` is how CI runs the unit tests: without the `python` feature.
- Patented techniques are declined (Content-Aware Scale); see [[Parity]].

## Related

[[Architecture]] · [[Engine-Service]] · [[Plug-ins-Recipes-and-Python]]
