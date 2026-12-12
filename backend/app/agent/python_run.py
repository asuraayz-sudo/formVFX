from __future__ import annotations

import asyncio
import os
import sys
import tempfile
from pathlib import Path

from ..core import config

MAX_OUTPUT = 64_000
DEFAULT_SECONDS = 60
MAX_SECONDS = 600
KEEP_ENV = ("PATH", "HOME", "USERPROFILE", "SYSTEMROOT", "WINDIR", "TEMP", "TMP", "TMPDIR", "LANG", "LC_ALL")


def package_dir() -> Path | None:
    frozen = config.bundle_dir() / "formvfx_python"
    if (frozen / "formvfx" / "__init__.py").is_file():
        return frozen
    root = config.repo_root()
    if root and (root / "python" / "formvfx" / "__init__.py").is_file():
        return root / "python"
    return None


def _command(script: Path) -> list[str]:
    if config.FROZEN:
        return [sys.executable, "--python", str(script)]
    return [sys.executable, "-I", str(script)]


def _wrapper(code: str, pkg: Path) -> str:
    return f"import sys\nsys.path.insert(0, {str(pkg)!r})\n__name__ = '__main__'\n" + code


async def run(code: str, seconds: float | None = None, token: str | None = None, agent: str | None = None, url: str | None = None) -> dict:
    pkg = package_dir()
    if pkg is None:
        return {"ok": False, "error": "the formvfx Python package is not in this build"}
    limit = max(1.0, min(float(seconds or DEFAULT_SECONDS), MAX_SECONDS))
    work = config.data_dir() / "agent-workspace" / "scripts"
    work.mkdir(parents=True, exist_ok=True)
    fd, name = tempfile.mkstemp(prefix="formvfx_", suffix=".py", dir=str(work))
    script = Path(name)
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        f.write(_wrapper(code, pkg))
    env = {k: v for k, v in os.environ.items() if k in KEEP_ENV}
    env["FORMVFX_URL"] = url or f"http://127.0.0.1:{config.PORT}"
    env["FORMVFX_AGENT_NAME"] = agent or "cli"
    env["PYTHONIOENCODING"] = "utf-8"
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    if token:
        env["FORMVFX_AGENT_TOKEN"] = token
    proc = await asyncio.create_subprocess_exec(*_command(script), cwd=str(work), env=env, stdin=asyncio.subprocess.DEVNULL, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
    timed_out = False
    try:
        out, err = await asyncio.wait_for(proc.communicate(), timeout=limit)
    except asyncio.TimeoutError:
        timed_out = True
        proc.kill()
        out, err = await proc.communicate()
    finally:
        try:
            script.unlink()
        except OSError:
            pass

    def clip(b: bytes) -> str:
        s = b.decode("utf-8", "replace")
        return s if len(s) <= MAX_OUTPUT else s[:MAX_OUTPUT] + f"\n[cut at {MAX_OUTPUT} characters]"

    result = {"ok": proc.returncode == 0 and not timed_out, "exitCode": proc.returncode, "stdout": clip(out), "stderr": clip(err), "seconds": limit}
    if timed_out:
        result["error"] = f"stopped after {limit:g} s (seconds raises the limit, up to {MAX_SECONDS})"
    return result
