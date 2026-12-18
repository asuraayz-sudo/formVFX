# Development Workflow

Engine: `native/fvx-core` (Rust, PyO3) loaded by `backend/` (FastAPI, Python 3.12, venv at `backend/venv`). Interface: `frontend/` (vanilla TypeScript and Vite on port 5250 with `host: false`, no framework). Desktop: `src-tauri/`. Android: `android/`. The `formvfx-skillset` skill in `.claude/skills/` maps the codebase for agents working on it, and `AGENTS.md` and `CLAUDE.md` hold the rules for agents.

## Conventions

- **Surgical edits.** Change one region at a time, by hand. No scripted rewrites, codemods, patch files or wholesale file rewrites.
- **No comments in code.** The reason behind a non-obvious decision goes in the HASHOUT log of the layer it touches (`native/fvx-core/HASHOUT_LOG.md`, `backend/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `android/HASHOUT_LOG.md`, `demo/HASHOUT_LOG.md`, `demos/keying/HASHOUT_LOG.md`, `demos/motion/HASHOUT_LOG.md`) as an entry anchored by file and symbol with the version. Read the log before changing that layer.
- **No emoji, no em dashes** in code, interface text or markdown.
- **Versions** are written with dots, `v0.82.1`, everywhere.
- **Commits** follow Conventional Commits with the version in the summary, for example `fix(interface): keep the palette focused while typing (0.2.1)`, made as `nodemode-ai <mackin@nodemode.ai>`.
- **Engine commands.** A change to the engine's commands, effects or MCP tools is followed in the same commit by `./formvfx agents sync`.
- **Pull requests** merge into main with a merge commit through the owner's `fpush` or `formpr`. The branch model is in `.docs/BRANCHING.md`.

## What CI checks

`.github/workflows/ci.yml` runs on pushes to main and `compile_v*` branches and on every pull request. formcompiler releases a commit only when it passed on that exact commit.

| Job | What it runs |
| --- | --- |
| `interface` | `npm ci`, `npm audit --audit-level=low`, `npm run build` in `frontend/` |
| `engine` | the engine venv and a dev build of the compositing engine, `python -m compileall`, `python formvfx_engine.py --selfcheck`, `./formvfx agents sync --check`, then boots the service and probes HTTP, a command over `/api/rpc` and MCP `initialize` and `tools/list` |
| `test` | `cargo test --locked --no-default-features --lib` in `native/fvx-core/`, `python -m pytest tests` in `backend/` (with FFmpeg for the movie render test), `setup/notices.py --check` |
| `window` | builds the interface and runs the Playwright smoke test in `frontend/tests/window` |
| `scripts` | `bash -n` on every launcher and setup script, `setup/lint_text.py` (no pictographs or em dashes), `py_compile` of `setup/*.py`, `setup/text_presets.py --check` |
| `desktop-shell` | `cargo check --locked` in `src-tauri/` with placeholder `frontend/dist` and sidecar files |

## Related

[[Releasing]] · [[Architecture]] · [[Troubleshooting]]
