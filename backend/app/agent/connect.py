from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

from ..core import config
from . import agent_lookup, claude_code, workspace

SKILL = "formvfx-harness"


def _files(folder: Path) -> dict:
    return {str(p.relative_to(folder)): p.read_bytes() for p in sorted(folder.rglob("*")) if p.is_file()}


def _backup(path: Path, dry: bool) -> None:
    if path.exists() and not dry:
        shutil.copy2(path, path.with_name(path.name + f".bak-{time.strftime('%Y%m%d-%H%M%S')}"))


def launch() -> str:
    command, _ = workspace.mcp_command()
    return command


def _copy_skill(to: Path, dry: bool, said: list) -> None:
    src = config.skills_source()
    for name in workspace.SKILLS:
        skill = src / name if src else None
        dest = to.parent / name
        if not skill or not skill.is_dir():
            said.append(f"  the {name} skill was not found in this build")
            continue
        if dest.exists() and _files(dest) == _files(skill):
            said.append(f"  skill already at {dest}")
            continue
        said.append(f"  skill -> {dest}")
        if not dry:
            shutil.rmtree(dest, ignore_errors=True)
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copytree(skill, dest)


def install_claude(home: Path, dry: bool, said: list) -> None:
    said.append("Claude Code:")
    cmd = launch()
    found = claude_code.located("claude")
    claude = found.path if found.state == "runs" else None
    if claude:
        env = claude_code.child_env(dict(os.environ), claude)
        have = agent_lookup.run([claude, "mcp", "get", "formvfx"], env, 60)
        if have.returncode == 0 and cmd in have.stdout:
            said.append("  MCP server formvfx already set (user scope)")
        else:
            said.append(f"  claude mcp add --scope user formvfx -- {cmd} mcp")
            if not dry:
                if have.returncode == 0:
                    agent_lookup.run([claude, "mcp", "remove", "formvfx", "--scope", "user"], env, 60)
                added = agent_lookup.run([claude, "mcp", "add", "--scope", "user", "formvfx", "--", cmd, "mcp"], env, 60)
                if added.returncode != 0:
                    raise subprocess.CalledProcessError(added.returncode, added.args, added.stdout, added.stderr)
    elif found.state == "broken":
        said.append(f"  {claude_code.said(found)} Once it starts, run: claude mcp add --scope user formvfx -- {cmd} mcp")
    else:
        said.append(f"  the claude command is not installed here; once it is, run: claude mcp add --scope user formvfx -- {cmd} mcp")
    _copy_skill(home / ".claude" / "skills" / SKILL, dry, said)


def install_codex(home: Path, dry: bool, said: list) -> None:
    said.append("Codex:")
    cmd = launch().replace("\\", "\\\\")
    cfg = Path(os.environ.get("CODEX_HOME", home / ".codex")) / "config.toml"
    block = f'[mcp_servers.formvfx]\ncommand = "{cmd}"\nargs = ["mcp"]\nstartup_timeout_sec = 90\ntool_timeout_sec = 600\n'
    text = cfg.read_text(encoding="utf-8") if cfg.exists() else ""
    found = re.search(r"(?ms)^\[mcp_servers\.formvfx\]\n.*?(?=^\[|\Z)", text)
    if found and found.group(0).strip() == block.strip():
        said.append(f"  MCP server formvfx already in {cfg}")
    else:
        said.append(f"  MCP server formvfx -> {cfg}")
        if not dry:
            _backup(cfg, dry)
            cfg.parent.mkdir(parents=True, exist_ok=True)
            new = text[: found.start()] + block + "\n" + text[found.end():] if found else (text.rstrip("\n") + "\n\n" if text.strip() else "") + block
            cfg.write_text(new, encoding="utf-8")
    _copy_skill(home / ".agents" / "skills" / SKILL, dry, said)


def install_cursor(home: Path, dry: bool, said: list) -> None:
    said.append("Cursor:")
    cfg = home / ".cursor" / "mcp.json"
    raw = cfg.read_text(encoding="utf-8") if cfg.exists() else ""
    data = json.loads(raw) if raw.strip() else {}
    entry = {"command": launch(), "args": ["mcp"]}
    if data.get("mcpServers", {}).get("formvfx") == entry:
        said.append(f"  MCP server formvfx already in {cfg}")
    else:
        said.append(f"  MCP server formvfx -> {cfg}")
        if not dry:
            _backup(cfg, dry)
            data.setdefault("mcpServers", {})["formvfx"] = entry
            cfg.parent.mkdir(parents=True, exist_ok=True)
            cfg.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    _copy_skill(home / ".agents" / "skills" / SKILL, dry, said)


def _ours(entry: object) -> bool:
    return isinstance(entry, dict) and entry.get("args") == ["mcp"] and Path(str(entry.get("command", ""))).name == Path(launch()).name


def install_antigravity(home: Path, dry: bool, said: list) -> None:
    said.append("Antigravity:")
    cfg = home / ".gemini" / "config" / "mcp_config.json"
    older = home / ".gemini" / "antigravity-cli" / "mcp_config.json"
    if older.exists() and not cfg.exists():
        said.append(f"  an older file was seen at {older} and left alone; the documented file is {cfg}")
    try:
        data = json.loads(cfg.read_text(encoding="utf-8") or "{}") if cfg.exists() else {}
    except ValueError:
        data = None
    if not isinstance(data, dict) or not isinstance(data.get("mcpServers", {}), dict):
        said.append(f"  {cfg} is not an MCP servers file formvfx can read; left alone")
        return
    entry = {"command": launch(), "args": ["mcp"]}
    have = data.get("mcpServers", {}).get("formvfx")
    if have == entry:
        said.append(f"  MCP server formvfx already in {cfg}")
    elif have is not None and not _ours(have):
        said.append(f"  {cfg} has a server named formvfx that formvfx did not write; left alone")
    else:
        said.append(f"  MCP server formvfx -> {cfg}")
        if not dry:
            _backup(cfg, dry)
            data.setdefault("mcpServers", {})["formvfx"] = entry
            cfg.parent.mkdir(parents=True, exist_ok=True)
            part = cfg.with_name(cfg.name + f".part-{os.getpid()}")
            part.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
            os.replace(part, cfg)


def _toml_entry(block: str) -> dict:
    out = {}
    for key in ("command", "args"):
        found = re.search(rf'(?m)^{key}\s*=\s*(.+?)\s*$', block)
        if found:
            try:
                out[key] = json.loads(found.group(1))
            except ValueError:
                out[key] = found.group(1)
    return out


def install_grok(home: Path, dry: bool, said: list) -> None:
    said.append("Grok Build:")
    cfg = home / ".grok" / "config.toml"
    cmd = launch()
    block = f"[mcp_servers.formvfx]\ncommand = {json.dumps(cmd)}\nargs = [\"mcp\"]\nenabled = true\nstartup_timeout_sec = 90\n"
    try:
        text = cfg.read_text(encoding="utf-8") if cfg.exists() else ""
    except (OSError, UnicodeDecodeError):
        said.append(f"  {cfg} could not be read as text; left alone")
        return
    found = re.search(r"(?ms)^\[mcp_servers\.formvfx\][ \t]*\n.*?(?=^\[|\Z)", text)
    if re.search(r'(?m)^\s*disabled_mcp_servers\s*=\s*\[[^\]]*"formvfx"', text):
        said.append(f"  formvfx is on the disabled_mcp_servers list in {cfg}; left alone (grok mcp enable formvfx turns it on)")
    elif found and found.group(0).strip() == block.strip():
        said.append(f"  MCP server formvfx already in {cfg}")
    elif found and not _ours(_toml_entry(found.group(0))):
        said.append(f"  {cfg} has a server named formvfx that formvfx did not write; left alone")
    else:
        said.append(f"  MCP server formvfx -> {cfg}")
        if not dry:
            _backup(cfg, dry)
            cfg.parent.mkdir(parents=True, exist_ok=True)
            new = text[: found.start()] + block + "\n" + text[found.end():] if found else (text.rstrip("\n") + "\n\n" if text.strip() else "") + block
            part = cfg.with_name(cfg.name + f".part-{os.getpid()}")
            part.write_text(new, encoding="utf-8")
            os.replace(part, cfg)
    _copy_skill(home / ".grok" / "skills" / SKILL, dry, said)


def install_opencode(home: Path, dry: bool, said: list) -> None:
    said.append("OpenCode:")
    base = Path(os.environ.get("XDG_CONFIG_HOME") or home / ".config")
    cfg = base / "opencode" / "opencode.json"
    try:
        data = json.loads(cfg.read_text(encoding="utf-8") or "{}") if cfg.exists() else {}
    except (OSError, ValueError):
        data = None
    servers = data.get("mcp", {}).get("servers", {}) if isinstance(data, dict) and isinstance(data.get("mcp", {}), dict) else None
    if not isinstance(servers, dict):
        said.append(f"  {cfg} is not an OpenCode settings file formvfx can read; left alone")
        return
    entry = {"type": "local", "command": [launch(), "mcp"]}
    have = servers.get("formvfx")
    if have == entry:
        said.append(f"  MCP server formvfx already in {cfg}")
    elif isinstance(have, dict) and (have.get("command") or [None])[-1:] != ["mcp"]:
        said.append(f"  {cfg} has a server named formvfx that formvfx did not write; left alone")
    else:
        said.append(f"  MCP server formvfx -> {cfg}")
        if not dry:
            _backup(cfg, dry)
            data.setdefault("$schema", "https://opencode.ai/config.json")
            data.setdefault("mcp", {}).setdefault("servers", {})["formvfx"] = entry
            cfg.parent.mkdir(parents=True, exist_ok=True)
            part = cfg.with_name(cfg.name + f".part-{os.getpid()}")
            part.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
            os.replace(part, cfg)
    _copy_skill(home / ".agents" / "skills" / SKILL, dry, said)


CLIENTS = {"claude": install_claude, "codex": install_codex, "cursor": install_cursor, "antigravity": install_antigravity, "grok": install_grok, "opencode": install_opencode}


def install(which: list[str] | None = None, dry: bool = False) -> list[str]:
    workspace.ensure()
    home = Path(os.environ.get("HOME", str(Path.home())))
    said: list[str] = []
    for w in which or list(CLIENTS):
        if w in CLIENTS:
            CLIENTS[w](home, dry, said)
        else:
            said.append(f"unknown client {w} (claude, codex, cursor, antigravity, grok or opencode)")
    return said


def clients() -> dict:
    return {name: claude_code.located(name).path is not None for name in CLIENTS}
