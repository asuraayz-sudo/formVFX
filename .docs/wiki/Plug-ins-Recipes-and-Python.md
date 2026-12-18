# Plug-ins, Recipes and Python

formvfx can be extended in five ways, each with its own document in `docs/`: WebAssembly effect plug-ins and OpenFX plug-ins (`docs/PLUGINS.md`), procedural recipes, small effect graphs that live on a layer like one effect (`docs/RECIPES.md`), the `formvfx` Python package that drives the open project (`docs/PYTHON.md`), scripts with ScriptUI panels in the expression language, and Form extensions that follow the Form Extension Contract, API 1 (`docs/EXTENSIONS.md`). Generate with Comfy sends a layer to the person's own ComfyUI server through the Comfy-FormBridge-Suite pack.

## Layout

| Path | What lives there |
| --- | --- |
| `native/fvx-core/src/effects/plugin.rs` | The WebAssembly plug-in host: JSON parameters, a sandbox with no file or network access, a 2 GB memory limit and a time limit |
| `native/fvx-core/src/effects/ofx.rs`, `ofxgl.rs` | The OpenFX host: property and suite tables, an instance pool, a crash guard, the overlay draw suite |
| `native/plugins/radial-tint/` | A sample WebAssembly plug-in in Rust |
| `native/fvx-core/src/effects/recipe.rs`, `recipes.json` | Recipe graphs and the built-in recipe library |
| `native/fvx-core/src/engine/cmd/recipe.rs` | The recipe commands |
| `frontend/src/panels/recipe-editor.ts` | The Recipe Editor's node view and preview |
| `.claude/skills/formvfx-recipes/` | The agents' skill for recipes |
| `python/formvfx/__init__.py` | The `formvfx` package, standard library only, talking to `FORMVFX_URL` or `http://127.0.0.1:$FORMVFX_PORT` |
| `backend/app/agent/python_run.py` | The `run_python` MCP tool |
| `native/fvx-core/src/expr/script.rs`, `scriptui.rs` | Scripts and ScriptUI panels |
| `backend/app/services/formext_host.py`, `frontend/src/formext/` | The Form extension host |
| `backend/app/routers/comfy.py`, `backend/app/services/formbridge.py`, `frontend/src/panels/comfy.ts` | Generate with Comfy |

## How it works

Plug-ins in the Plug-ins folder load at start; Effect > Load Plug-in... loads one and can install it. `./formvfx plugins check` renders each OpenFX plug-in in its own process and reports which work, so a crashing plug-in is found before it is used. A recipe is one undo step to apply and is saved with the project; the library applies recipes by name, for people and agents (`recipe_*` and `proc_*` tools). Python scripts run from an agent (`run_python`), from the person's own Python with the repository's `python` folder on the path, or with the desktop app's engine as `formvfx-engine --python script.py`.

## The contract

1. A plug-in sees only the buffers formvfx hands it. Never widen the WebAssembly sandbox.
2. OpenFX plug-ins are desktop libraries and do not load on Android.
3. Everything these extend goes through engine commands, so it undoes and agents can see it.
4. Comfy tools take no server address and no file path; the address comes from the panel.

## Gotchas

- Plug-ins built against a proprietary host SDK are native code for that host and do not load.
- An OpenFX plug-in that crashes is caught by the crash guard, but test new ones with `./formvfx plugins check` first.

## Related

[[Compositing-Engine]] · [[Agents-and-MCP]] · [[Manual-Effects-and-3D]]
