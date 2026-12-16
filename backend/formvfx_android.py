import logging
import os
import socket
import threading
import time
from pathlib import Path

START_LIMIT = 120.0
_HELD: dict = {}


class NotOnAndroid(RuntimeError):
    pass


def _free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def _programs(native: str) -> None:
    for program in ("ffmpeg", "ffprobe"):
        packed = Path(native) / f"lib{program}.so" if native else None
        if packed and packed.is_file():
            os.environ[f"FORMVFX_{program.upper()}"] = str(packed)


def _environment(home: str, dist: str, port: int) -> Path:
    data = Path(home) / "Formvfx"
    os.environ["HOME"] = home
    os.environ["FORMVFX_DATA_DIR"] = str(data)
    os.environ["FORMVFX_PORT"] = str(port)
    os.environ["FORMVFX_PLATFORM"] = "android"
    os.environ["FORMVFX_DESKTOP"] = "1"
    os.environ["FORMVFX_WINDOW_KEY_STDOUT"] = "1"
    os.environ["FORMVFX_AUTOSTART"] = "0"
    os.environ.setdefault("TMPDIR", str(Path(home) / "tmp"))
    Path(os.environ["TMPDIR"]).mkdir(parents=True, exist_ok=True)
    if dist and os.path.isfile(os.path.join(dist, "index.html")):
        os.environ["FORMVFX_DIST"] = dist
    return data


def available() -> tuple[bool, str]:
    from app import native

    return native.available()


def start(home: str, dist: str, native: str = "") -> str:
    if _HELD.get("address"):
        return _HELD["address"]
    here = Path(__file__).resolve().parent
    port = _free_port()
    data = _environment(home, dist or str(here / "formvfx_dist"), port)
    _programs(native)
    ok, why = available()
    if not ok:
        raise NotOnAndroid(f"FormVFX's compositing engine is not available on Android on this device ({why})")

    import uvicorn

    from app.core import config, runtime

    try:
        runtime.start_logging(config.data_dir())
    except OSError:
        pass
    log = logging.getLogger("formvfx")
    from app.core import window_key
    from app.main import app

    config.PORT = port
    server = uvicorn.Server(uvicorn.Config(app, host="127.0.0.1", port=port, loop="asyncio", http="h11", ws="wsproto",
                                           lifespan="on", log_level="info", access_log=False))
    failure: list[BaseException] = []

    def serve() -> None:
        try:
            server.run()
        except BaseException as err:
            failure.append(err)
            log.exception("the engine stopped on an error")

    thread = threading.Thread(target=serve, name="formvfx-engine", daemon=True)
    thread.start()
    deadline = time.monotonic() + START_LIMIT
    while not server.started:
        if failure or not thread.is_alive():
            raise RuntimeError(f"the engine stopped before it served: {failure[0] if failure else 'no reason given'}")
        if time.monotonic() > deadline:
            raise RuntimeError(f"the engine did not start within {int(START_LIMIT)} seconds")
        time.sleep(0.05)
    log.info("android engine serving on 127.0.0.1:%s with data in %s", port, data)
    _HELD.update(server=server, thread=thread, address=f"http://127.0.0.1:{port}\n{window_key.KEY}")
    return _HELD["address"]


def alive() -> bool:
    thread = _HELD.get("thread")
    return bool(thread and thread.is_alive())


def stop() -> None:
    server = _HELD.get("server")
    if server is not None:
        server.should_exit = True
