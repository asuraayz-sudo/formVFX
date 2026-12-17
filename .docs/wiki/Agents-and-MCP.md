# Agents and MCP

formvfx exposes all of its commands to agents. Changes they make appear in the window live and are ordinary undo steps. The MCP server has 43 tools over two transports: streamable HTTP at `/mcp` on the engine (127.0.0.1:8250 when run from source) and stdio through `./formvfx mcp`, which starts the engine when needed.

## Layout

| Path | What lives there |
| --- | --- |
| `backend/app/routers/mcp.py` | The `/mcp` endpoint and `/api/agents/consent` |
| `backend/app/agent/tools.py` | The MCP tool table and each tool's handler |
| `backend/app/agent/consent.py` | Per-tab tokens, Always allow, Forget all, which calls change the project |
| `backend/app/agent/stdio.py`, `setup/mcp_stdio.py` | The stdio transport |
| `backend/app/agent/connect.py` | `./formvfx agents install` for each client |
| `backend/app/agent/programs.py`, `agent_lookup.py`, `claude_code.py`, `terminals.py`, `workspace.py` | Finding, installing and starting agent programs in dock tabs |
| `backend/app/agent/chat.py`, `backend/app/routers/assistant.py`, `backend/app/providers.py` | The Chat tab and the Assistant panel with its providers |
| `backend/app/agent/cli.py`, `setup/fx.py` | The command line (`./formvfx exec` and the rest) |
| `frontend/src/dock/`, `frontend/src/dock-adapter.ts` | The family agent dock |
| `setup/agents.py` | `./formvfx agents sync` (skill references and `agents/manifest.json`) and `install` |
| `.claude/skills/formvfx-harness/`, `.claude/skills/formvfx-recipes/`, `.claude/skills/formvfx-skillset/` | The skills |

## Connecting each client

| Client | How |
| --- | --- |
| All at once | `./formvfx agents install [--dry-run] [claude codex cursor antigravity grok opencode]` sets them up for your account and backs up any file it changes |
| Claude Code | `claude mcp add --scope user formvfx -- <formvfx> mcp` plus the skill in `~/.claude/skills`; in this repository `.mcp.json` runs `./formvfx mcp`; or run `./formvfx claude` |
| Codex | `[mcp_servers.formvfx]` in `~/.codex/config.toml`; in this repository `.codex/config.toml` |
| Cursor | `~/.cursor/mcp.json`; in this repository `.cursor/mcp.json` |
| Antigravity | the MCP server only, in `~/.gemini/config/mcp_config.json` |
| Grok Build | `[mcp_servers.formvfx]` in `~/.grok/config.toml` and the skill in `~/.grok/skills` |
| OpenCode | a local server entry `formvfx` in `~/.config/opencode/opencode.json` (or under `XDG_CONFIG_HOME`) |

`./formvfx agents status` shows which clients are on this computer and whether the skill is in step.

## In the terminal dock

The terminal dock (Cmd or Ctrl+J) sits under the panels, or at their right from the side button in its head, remembers whether it was open, and holds tabs: shells in formvfx's agent workspace (`~/Formvfx/agent-workspace`), Claude Code tabs and one Chat tab. The robot button starts Claude Code there, and More agents starts Codex, Cursor, Antigravity (Google's `agy` program), Grok Build (xAI's `grok` program), OpenCode or Ollama when installed; Codex and Cursor find the `formvfx` MCP server and the `formvfx-harness` skill in the folder, an Antigravity tab gets its own MCP entry in its folder's `.agents/mcp_config.json` and a Grok Build tab in its folder's `.mcp.json` while it is open; OpenCode opens connected to formvfx, and Ollama opens the local model chosen in Settings, Providers. On Android the dock has no terminal tabs; agents start in Termux instead ([[Android]]). formvfx looks for the programs on its own PATH, in their usual install folders and on your shell's PATH, and a program it cannot find or start is listed with where it looked and how to install it, with an Install button that runs its maker's install command in a terminal tab. Agents started with the Claude Code, Codex, Cursor, Antigravity, Grok Build and OpenCode buttons are trusted and never see a permission prompt; a program you start yourself in a shell tab asks like any outside agent. Tabs keep running while the dock is hidden, and Restart runs a tab's program again.

Window > Start Claude Code (Shift+Cmd or Ctrl+J) opens the dock with a Claude Code tab in one step; the line under the dock sends it a request in plain words. The title bar's Agent button has the same entries.

## The Chat tab

Window > Chat with Claude (Alt+Cmd or Ctrl+J) opens a chat that answers in formatted text and shows each formvfx tool it uses as it goes, for people who would rather not use a terminal. Its bar shows how much of Claude's memory the conversation uses and what it has cost, stops a reply, starts a new chat, continues the conversation in a Claude Code tab (Open in Claude Code) or brings one in from a Claude Code tab (From Claude Code...). It needs Claude Code installed and signed in; its changes are undo steps like any other.

## From this repository or anywhere

- In the repository, `.mcp.json` (Claude Code), `.codex/config.toml` (Codex) and `.cursor/mcp.json` (Cursor) run `./formvfx mcp`.
- `./formvfx agents install` (or Install in the Agents panel) adds the MCP server and the skill to your Claude Code, Codex and Cursor setup and the MCP server to Antigravity's (`~/.gemini/config/mcp_config.json`), backing up any file it changes.
- The first change from an outside agent asks in the formvfx window, naming the agent and what it asked for: Deny, Allow once (that one call; the next change asks again) or Always allow for that agent (remembered). The question appears above any open dialog, waits its turn when another is open, and closes by itself when the agent goes away. Reads never ask. Only the window can answer, and Forget all in the Agents panel clears the remembered list. `FORMVFX_AGENTS=deny` on the engine refuses every agent's changes without asking: outside agents, including ones you chose Always allow for, and formvfx's own Chat and its Claude Code, Codex, Cursor and Antigravity tabs. You still edit in the window, agents can still read, and no setting skips the question. With no window open an outside agent's changes are refused, so open formvfx first, or start the agent from the Claude Code, Codex, Cursor or Antigravity button in formvfx.

## The tools

`status`, `list_commands`, `describe_command`, `execute`, `batch`, `get_comp`, `get_layer`, `get_property`, `set_property`, `set_keyframes`, `apply_effect`, `recipe_list`, `recipe_describe`, `recipe_apply`, `recipe_build`, `recipe_validate`, `recipe_save`, `proc_bind`, `proc_graph`, `proc_preview`, `list_effects`, `text_preset`, `shapes_from_svg`, `planar_track`, `object_matte`, `render_frame`, `contact_sheet`, `render`, `run_python`, `dynamic_link`, `project`, `import_files`, `run_script`, `history`, `ui`, `wait`, `guide`, `extensions_list`, `extension_command`, `comfy_status`, `comfy_workflows`, `comfy_run`, `comfy_job` (43). The full reference is `.claude/skills/formvfx-harness/references/tools.md`; `agents/manifest.json` lists the 20 that only read.

The four `comfy_` tools drive the Generate with Comfy panel's loop against the ComfyUI server saved in the panel's address field. `comfy_status`, `comfy_workflows` and `comfy_job` only read and never ask; `comfy_run` asks once in the formvfx window like any change, sends the selected layer over the work area (or the layers and frame ranges it is given), and returns a job to follow with `comfy_job` until it is done, failed or cancelled. A finished job has landed footage above the source layer as one undo step. No tool takes a server address or a file path, so an agent cannot point formvfx at another server or send a file from disk; `guide comfy` explains the loop.

## Command line

```bash
./formvfx state
./formvfx commands layer.new
./formvfx describe layer.newText
./formvfx exec comp.new '{"name": "Promo", "width": 1920, "height": 1080, "duration": 6}'
./formvfx batch '[{"command": "layer.newText", "params": {"text": "Hello"}}]'
./formvfx frame out.png --time 1.5
```

The command line counts as an outside agent. `state`, `commands`, `describe`, `frame` and every command that only reads never ask. `exec` or `batch` with a command that changes the project, and `render`, ask once in the formvfx window like any outside agent (Allow Always covers later runs). They fail with the reason when no window is open or when `FORMVFX_AGENTS=deny` is set, so a script that changes the project needs the formvfx window open and answered first.

## The skill

`.claude/skills/formvfx-harness` (mirrored to `.agents/skills`) teaches agents the model, the build loop and each area of the application, with recipes that were run against the engine. Its references for commands, effects, property paths and tools are generated by `./formvfx agents sync` from the engine itself. `.claude/skills/formvfx-recipes` (also mirrored) teaches procedural recipes, and `.claude/skills/formvfx-skillset` is for developing formvfx itself.

## The contract

1. Every tool is a thin layer over engine commands through the one dispatcher, so a tool never edits the project in a way the window cannot undo.
2. A new tool goes into `TOOLS` in `backend/app/agent/tools.py` with its `readOnlyHint`; a tool that changes the project asks through `backend/app/agent/consent.py`.
3. After changing commands, effects or tools, run `./formvfx agents sync` in the same commit. CI runs `./formvfx agents sync --check` and fails on drift.
4. No tool takes a server address for Comfy or a file path to send, so an agent cannot point formvfx elsewhere.

## Gotchas

- With no window open, an outside agent's changes are refused: open formvfx first, or start the agent from a dock button.
- `FORMVFX_AGENTS=deny` refuses every agent's changes, including the in-app tabs; it cannot be used to skip the question.
- The installed app answers `formvfx mcp` with no window open (since v0.82.0), so FormPortal's `formportal app-mcp formvfx` works.

## Related

[[Architecture]] · [[Engine-Service]] · [[Plug-ins-Recipes-and-Python]]
