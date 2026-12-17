# Manual: Agents, Assistant and Comfy

AI help in FormVFX: agents in the terminal dock, the Chat tab, the Assistant panel, outside agents, and generating with your own ComfyUI server. Every change any of them makes is an ordinary undo step. Part of the [[User-Manual]]; the technical side is on [[Agents-and-MCP]].

## The Agent button and the terminal dock

The title bar's **Agent** button lists the Terminal, Claude Code, Chat, Codex, Cursor, Antigravity, Grok Build, OpenCode, Ollama, the Assistant and the Agent workspace.

- The terminal dock sits under the panels, or at their right from the side button in its head. **Cmd or Ctrl+J** shows and hides it; programs keep running while it is hidden.
- Its buttons open a new shell tab (plus), the Chat tab (speech bubble) and a Claude Code tab (robot), restart the current tab, or hide the dock.
- **Window > Start Claude Code** (Shift+Cmd or Ctrl+J) opens a Claude Code tab already connected to this window; the line under the dock sends it a request in plain words.
- **More agents** starts Codex, Cursor, Antigravity, Grok Build, OpenCode or Ollama. A program that is missing is listed with where FormVFX looked and an **Install** button that runs its maker's installer in a tab.
- Agents started from these buttons are trusted and never asked for permission.

## Chat

**Window > Chat with Claude** (Alt+Cmd or Ctrl+J) opens the Chat tab: formatted answers, each tool it uses as it goes, how much of Claude's memory the conversation uses and what it cost, Stop, a new chat, **Open in Claude Code** and **From Claude Code...**. It needs Claude Code installed and signed in.

## The Assistant panel and providers

**Settings > Providers** holds the language model providers: OpenCode and OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio and your own OpenAI-compatible address, each with its model and key. Keys stay in the system keychain, or without one in an encrypted key file in FormVFX's data folder that only your account can read. Turn on the Assistant there; then **Window > Assistant** asks the chosen model to change the project through FormVFX's own commands, one undo step each.

## Outside agents and permission

`./formvfx agents install` (or Install in the Agents panel) connects Claude Code, Codex, Cursor, Antigravity, Grok Build and OpenCode for your account.

- The first change from an outside agent asks in the window, naming the agent and what it asked for: **Deny**, **Allow once** or **Always allow** for that agent.
- Reads never ask. Only the window can answer. **Forget all** in the Agents panel clears the remembered list.
- With no FormVFX window open, an outside agent's changes are refused.
- Starting FormVFX with `FORMVFX_AGENTS=deny` refuses every agent's changes, including its own tabs.

## Generate with Comfy

**Window > Generate with Comfy** sends a layer to a ComfyUI server you run yourself, runs one of its workflows and brings the result back as footage. FormVFX ships no ComfyUI and no model.

1. **Install the pack**: put the Comfy-FormBridge-Suite pack in ComfyUI's `custom_nodes` folder and restart the server.
2. **Server address**: type it (default `http://127.0.0.1:8188`) and press **Test** or Enter. The panel reads Connected with the server's, the pack's and the device's details.
3. **Workflow**: pick one (erase, add, relight, find a mask, upscale, caption, clean a shot, animate a picture, track into a matte, SDR to scene-linear EXR, and more). Under the picker the panel says **Ready to run.** or what is missing: node packs, node types, models with their file names and folders. FormVFX never downloads models for you.
4. **Source**: the layer selected in the Timeline over the work area. A workflow with a mask slot takes the second selected layer as the mask.
5. **Run**: the panel follows the job (queue position, Running with the step, a preview, the seed). **Retry with another seed** and **Cancel** are beside it.
6. **Results** land as footage layers above the source, in a `Footage/comfy-<job>` folder next to the project, as one undo step. A returned matte becomes a luma track matte.

## On Android

Agents start in Termux instead of terminal tabs, and the Assistant works with any provider. See [[Manual-Android-and-Touch]].

## Related

[[Agents-and-MCP]] · [[Manual-Expressions-and-Scripting]]
