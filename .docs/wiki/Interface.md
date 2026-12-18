# Interface

The interface in `frontend/src/` is vanilla TypeScript built by Vite, with formvis's Studio Dark design files used verbatim. It renders engine state and sends commands; it holds no editing logic. A store pulls the engine's UI snapshot when the revision changes and emits granular events, so each panel redraws only what changed. Panels are built once and patched in place. The Vite dev server runs on localhost:5250 with `host: false`, so it is never exposed to the network.

## Layout

| Path | What lives there |
| --- | --- |
| `frontend/src/main.ts`, `frontend/src/app/app.ts` | Start-up, the window layout, the Start screen, Android agents |
| `frontend/src/engine/client.ts` | `Client`: the RPC and live socket to the engine, with the window key (`window-key.ts`) |
| `frontend/src/engine/store.ts` | `Store`: the snapshot, the revision and the change events panels listen to |
| `frontend/src/engine/frames.ts`, `playback.ts`, `peaks.ts` | `FrameStream` from `/api/viewer`, RAM preview with audio, audio peaks |
| `frontend/src/panels/` | One module per panel: `viewer.ts`, `timeline.ts`, `graph.ts`, `graph-side.ts`, `effect-controls.ts`, `effects-presets.ts`, `project.ts`, `flowchart.ts`, `tracker.ts`, `scopes.ts`, `essential.ts`, `comfy.ts`, `agents.ts`, `assistants.ts`, `recipe-editor.ts` and the rest |
| `frontend/src/ui/menubar.ts`, `palette.ts`, `keys.ts`, `shortcut-editor.ts` | Menus, the command palette (Cmd or Ctrl+K), key bindings and their editor |
| `frontend/src/ui/i18n.ts`, `frontend/src/ui/i18n/` | The 26 interface languages |
| `frontend/src/ui/titlebar.ts`, `native-menu.ts`, `platform.ts`, `termux.ts` | Title bar, macOS menu bar, the Android form factor, the Termux agent list |
| `frontend/src/ui/chat-pane.ts`, `providers.ts` | The Chat tab and the provider settings |
| `frontend/src/dock/`, `frontend/src/dock-adapter.ts` | The family agent dock |
| `frontend/src/formext/` | The Form extension host |
| `frontend/src/styles/tokens.css` | Design tokens, including the z-index scale |
| `frontend/tests/window/` | The Playwright smoke test |
| `frontend/HASHOUT_LOG.md` | Why the interface is the way it is |

## How it works

Every menu item, button and shortcut runs an engine command by id. The command palette lists them all, with every effect. Workspaces (Default, Animation, Effects, Text, Motion Tracking, Agent, Minimal) arrange panel groups; a panel tab dragged onto another group moves there, and the backtick key maximises the focused panel. Text, title, aria-label and placeholder strings are translated live from the language tables.

## The contract

1. No editing logic in the interface: compute nothing the engine owns, send a command instead.
2. Mount once and patch: never rebuild a live container to change one node, and reserve space for async content, so nothing flashes or shifts.
3. Colours, spacing, sizes and z-index only through the tokens in `frontend/src/styles/tokens.css`.
4. Icons are inline `currentColor` SVG (`frontend/src/ui/icons.ts`, `icons-vfx.ts`); no icon libraries.
5. Every new visible string goes into every language table.

## Gotchas

- `npm audit --audit-level=low` runs in CI: a dev dependency with an advisory fails the build.
- The store emits granular events; a panel that listens to everything will redraw on every revision and stutter during playback.

## Related

[[Architecture]] · [[Engine-Service]] · [[User-Manual]]
