---
name: agent-substrate
description: How agents reach formvfx. Use to add or change an MCP tool or guide text, change consent and trust, the agent workspace files, the stdio relay, the formvfx command line, client installation for Claude Code, Codex and Cursor, or the formvfx-harness skill and its generated references.
---

# agent-substrate

## Pieces

| Piece | File | Notes |
| --- | --- | --- |
| MCP tools, guides, instructions, prompt | `backend/app/agent/tools.py` | `TOOLS` (schemas and annotations), `GUIDES`, `INSTRUCTIONS`, `call()` |
| MCP transport | `backend/app/routers/mcp.py` | Streamable HTTP at `/mcp`, protocol versions 2025-03-26 to 2026-07-28 |
| stdio relay | `backend/app/agent/stdio.py`, `setup/mcp_stdio.py` | `./formvfx mcp`; finds or starts the engine, forwards each line |
| Consent | `backend/app/agent/consent.py` | one token per Claude Code, Codex or Cursor tab and per Chat run (`issue()`, `revoke()`), `FORMVFX_AGENTS` policy (`deny` or ask; `deny` stops every agent's changes, the app's own tabs included), the question through the bus (`consent` event with `requestId`, `agent`, `what`, `answers`, `scope`, `expiresAt`; answers `deny`, `once`, `session`, `always`; `consentClosed` when it is answered or runs out), remembered clients sealed in `agents.json` |
| Agent programs | `backend/app/agent/programs.py` | `GET /api/terminal/agents`: Claude Code, Codex and Cursor found or not, version, signed in when the engine can tell, the install line |
| Workspace | `backend/app/agent/workspace.py`, `templates/` | `~/Formvfx/agent-workspace`: CLAUDE.md, AGENTS.md, `.mcp.json`, `.claude/settings.json`, `.codex/config.toml`, `.cursor/mcp.json`, `bin/formvfx`, the harness skill |
| Client setup | `backend/app/agent/connect.py`, `setup/agents.py install` | user-scope MCP entries and skill copies, backups before changes |
| CLI | `backend/app/agent/cli.py`, `setup/fx.py` | `state`, `commands`, `describe`, `exec`, `batch`, `frame`, `render` |
| Agent dock programs | `backend/app/agent/terminals.py`, `claude_code.py` | Claude Code, Codex, Cursor, Antigravity, Grok Build, OpenCode (its tab gets `opencode.json` with the MCP entry and the token read from `FORMVFX_AGENT_TOKEN`) and Ollama (`ollama run` with the model chosen for Ollama in Providers); OpenCode and Ollama are added to the shared finder with `agent_lookup.register`, never by editing it |
| Providers and the Assistant | `backend/app/providers.py`, `backend/app/routers/assistant.py`, `frontend/src/ui/providers.ts` | the `providers` and `assistant` preferences (contract C2), keys in the system keychain, or where there is none in the encrypted `provider-keys.sealed` (mode 0600, key derived per install), the endpoint per model for OpenCode Zen, and `/api/assistant`, which runs the MCP tools through the model's tool calls; off until turned on |
| FormPortal's folders | `backend/app/formportal_paths.py` | `portal_root()`, `apps_folder(product)`, `install_path(product, channel)` read exactly as FormPortal reads them (contract C1) |
| Installed app | `src-tauri/src/packaged.rs` | `formvfx mcp` and the CLI verbs in the installed program hand over to the engine sidecar with no window, which is what `formportal app-mcp formvfx` starts |
| Skill generator | `setup/agents.py sync` | writes `references/commands.md`, `effects.md`, `property-paths.md`, `tools.md` from the native engine and `TOOLS`, mirrors to `.agents/skills`, and writes `agents/manifest.json` (tools, read-only and approval-gated tools, skills; `--manifest-only` needs no built engine) |

## Adding a tool

1. Add the schema to `TOOLS` with `_tool(name, description, props, required, read=..., destructive=..., idempotent=...)`. Write the description for a model choosing among tools: what it returns, units, defaults.
2. Handle it in `call()`; reuse `ex()` (one command) and `rpc.dispatch` rather than touching the engine directly. Return `text(...)`, `image(...)` or `fail(...)` with a message that says how to recover.
3. Read-only tools set `read=True` so consent never asks.
4. `./formvfx agents sync`, then add or adjust the sub-skill in `.claude/skills/formvfx-harness` that teaches it, and run the god-tier validator over the pack.
5. Exercise it through the stdio relay against a running engine before committing.

## Facts to keep straight

- `engine.batch` references count from 1 (`"$1.layer"`).
- Keyframe commands take layer seconds; `set_keyframes` converts.
- `prop.set` takes menu indices, not names.
- Every claim in the harness skill is checked against the engine; recipes are sequences that ran.
