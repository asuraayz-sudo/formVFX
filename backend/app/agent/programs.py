from __future__ import annotations

import json
import os
import subprocess
import threading
import time
from pathlib import Path

from .. import providers
from . import agent_lookup, claude_code, terminals

INSTALL = {kind: agent_lookup.install(kind) for kind in terminals.AGENTS}
_cache: dict = {"at": 0.0, "value": None}


def install_tab(kind: str, base_url: str, cols: int, rows: int) -> terminals.Session:
    title = terminals.TITLES.get(kind)
    if title is None:
        raise ValueError(f"No agent program named {kind}")
    env = terminals.environment(base_url)
    argv = agent_lookup.install_argv(kind, env)
    if not argv:
        raise ValueError(f"formvfx has no install command for {title} on this computer")
    named = f"Install {title}"
    running = next((s for s in terminals.SESSIONS.values() if s.kind == "shell" and s.alive and s.title == named), None)
    if running is not None:
        return running
    session = terminals.open_session("shell", argv, env, cols, rows, named, str(Path.home()), f"$ {agent_lookup.install(kind)}\r\n")
    threading.Thread(target=_forget_when_done, args=(session,), name=f"install-{session.id}", daemon=True).start()
    return session


def _forget_when_done(session: terminals.Session) -> None:
    while session.alive:
        time.sleep(1.0)
    agent_lookup.forget()
    _cache.update(at=0.0, value=None)
    claude_code._cache.update(at=0.0, info=None)


def find(kind: str) -> str | None:
    return claude_code.located(kind).path


def _run(path: str, *args: str, timeout: float = 10) -> str | None:
    try:
        out = agent_lookup.run([path, *args], claude_code.child_env(dict(os.environ), path), timeout)
    except (OSError, subprocess.SubprocessError):
        return None
    return (out.stdout or out.stderr).strip()


def _signed_in(kind: str, path: str) -> bool | None:
    if kind != "claude":
        return None
    if os.environ.get("ANTHROPIC_API_KEY") or os.environ.get("CLAUDE_CODE_OAUTH_TOKEN"):
        return True
    try:
        data = json.loads(_run(path, "auth", "status", timeout=15) or "")
    except ValueError:
        return None
    return bool(data.get("loggedIn")) if isinstance(data, dict) and "loggedIn" in data else None


def status(fresh: bool = False) -> dict:
    now = time.monotonic()
    if not fresh and _cache["value"] is not None and now - _cache["at"] < 60:
        return _cache["value"]
    out = {}
    for kind, binary in terminals.AGENTS.items():
        found = claude_code.located(kind, fresh)
        out[kind] = agent_lookup.answer(found, INSTALL[kind], claude_code.OTHERWISE) | {
            "signedIn": _signed_in(kind, found.path) if found.state == "runs" and found.path else None,
            "install": INSTALL[kind],
            "program": binary,
            "title": terminals.TITLES[kind],
            "label": terminals.TITLES[kind],
        }
    ollama = out.get("ollama")
    if ollama and not ollama.get("installed"):
        server = providers.preset("ollama")
        if server and providers.answers({"id": "ollama", "kind": "preset", "name": "Ollama", "base_url": server.base_url}):
            ollama["note"] = ollama["said"] = f"An Ollama server answers at {server.base_url}; choose Ollama in Preferences, Providers to use its models in the Assistant panel."
    _cache.update(at=now, value=out)
    return out
