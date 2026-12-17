# Engine Service

The engine service is the Python FastAPI program in `backend/app/` that hosts the compositing engine. It runs one `fvx_core.Engine` on one thread and queues everything that touches it there; a tick drains engine events, polls background jobs and autosaves. Every surface (the interface's socket, HTTP, MCP, the command line, Live Link) goes through one JSON-RPC dispatcher, so all of them see the same commands and the same permission rules. It listens on 127.0.0.1:8250 when run from source; the desktop app starts it on a free port.

## Layout

| Path | What lives there |
| --- | --- |
| `backend/app/main.py` | The app: the routers, the built interface served from `frontend/dist`, startup and shutdown |
| `backend/app/native.py` | Loading `fvx_core` |
| `backend/app/engine/host.py` | `EngineHost`: the engine thread, its queue, revision, activity and errors |
| `backend/app/engine/bus.py` | Engine events to connected clients |
| `backend/app/engine/rpc.py` | `dispatch` and `execute`: the one JSON-RPC dispatcher; render, object matte and extension calls |
| `backend/app/engine/link.py` | Live Link: a composition served to another app as a clip, from the open project or a side engine for another saved project |
| `backend/app/routers/live.py`, `rpc.py`, `viewer.py` | `/api/live` (state and commands), `/api/rpc`, `/api/viewer` (frames streamed as binary, latest request first) and the frame, thumbnail, peaks and audio routes |
| `backend/app/routers/files.py`, `system.py`, `terminal.py` | The file dialog's roots and lists, health and settings, terminal tabs |
| `backend/app/routers/comfy.py`, `backend/app/services/formbridge.py` | Generate with Comfy through the Comfy-FormBridge-Suite pack |
| `backend/app/routers/formext.py`, `extensions.py`, `backend/app/services/formext_host.py`, `backend/app/formportal_paths.py` | Form extensions and FormPortal's install folders |
| `backend/app/core/config.py` | Ports (8250 and 5250), `FORMVFX_*` settings, the data folder `~/Formvfx` (`FORMVFX_DATA_DIR`) |
| `backend/app/core/security.py`, `window_key.py`, `seal.py` | Loopback and origin checks, the per-launch window key, sealed settings |
| `backend/app/providers.py` | Language model providers for the Assistant panel; keys in the keychain or an encrypted key file |
| `backend/app/ffmpeg_fetch.py`, `ffmpeg_record.py` | FFmpeg download and the pinned release record (7.1.5-3) |
| `backend/tests/` | The pytest suites CI runs |
| `backend/HASHOUT_LOG.md` | Why the service is the way it is |

## How it works

A request names a command and parameters. `rpc.dispatch` checks the caller's permission (the window key for the window, a tab token or consent for agents), queues the call on `EngineHost`, and returns the engine's JSON result. When the revision changes, the bus tells every client and the interface pulls the new snapshot. Frames are requested by the viewer socket and the newest request always wins, so scrubbing never queues stale frames.

## The contract

1. Nothing calls `fvx_core` outside the engine thread; use `EngineHost`.
2. Every surface goes through `rpc.dispatch`; never add a route that changes the project around it, or permissions and undo diverge.
3. A route that changes anything checks the window key or agent consent, and stays on loopback.
4. Long work runs as an engine job and reports through the bus, not by holding a request open.

## Gotchas

- CI probes the service with the `x-formvfx-local: 1` header and a window key from `POST /api/window/key`; a probe without them is refused.
- `FORMVFX_AGENTS=deny` refuses every agent change at the service level.
- On Android the same service runs inside the app (`backend/formvfx_android.py`) at a free port.

## Related

[[Architecture]] · [[Compositing-Engine]] · [[Agents-and-MCP]] · [[Interface]]
