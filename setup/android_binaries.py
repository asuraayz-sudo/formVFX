"""Puts the programs the Android app runs into the APK: FFmpeg and ffprobe from formai-binaries' aarch64-linux-android
release, checked against backend/app/ffmpeg_record.py, as jniLibs/arm64-v8a/libffmpeg.so and libffprobe.so (Android runs
programs only from the app's native library folder), and, because that build is --enable-shared, every library of its
lib-aarch64-linux-android/ folder beside them under its own name, where the programs find them; with the release's
licence texts for the notices.

  python3 setup/android_binaries.py --jnilibs android/staged/jniLibs --texts android/staged/ffmpeg

Exit 2 when formai-binaries has no aarch64-linux-android release yet, unless FORMAI_ANDROID_ALLOW_MISSING_BINARIES=1.
"""
import argparse
import hashlib
import os
import re
import shutil
import sys
import tarfile
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RECORD = REPO / "backend" / "app" / "ffmpeg_record.py"
TRIPLE = "aarch64-linux-android"
SOURCES = ("https://github.com/nodemode-dev/formai-binaries/releases/download",)
DOCUMENTS = ("LGPL-2.1.txt", "THIRD-PARTY-NOTICES.txt", "ffmpeg-licence.json")


def record() -> tuple[str, list[tuple[str, str]]]:
    scope: dict = {}
    exec(compile(RECORD.read_text(encoding="utf-8"), str(RECORD), "exec"), scope)
    return scope["RELEASE"], list(scope["FILES"].get(TRIPLE, ()))


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def missing(release: str, why: str) -> int:
    print(f"formai-binaries has no {TRIPLE} release of ffmpeg-{release} yet; publish it first ({why})", file=sys.stderr)
    if os.environ.get("FORMAI_ANDROID_ALLOW_MISSING_BINARIES") == "1":
        print("FORMAI_ANDROID_ALLOW_MISSING_BINARIES=1: building without FFmpeg; the app says movies and audio files are not in this build")
        return 0
    return 2


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--jnilibs", required=True, type=Path)
    parser.add_argument("--texts", required=True, type=Path)
    args = parser.parse_args()
    release, pins = record()
    if not pins:
        return missing(release, f"backend/app/ffmpeg_record.py records no {TRIPLE} files")
    out = args.jnilibs / "arm64-v8a"
    with tempfile.TemporaryDirectory(prefix="formvfx-android-binaries-") as temp:
        archive = Path(temp) / "ffmpeg.tar.gz"
        url = f"{SOURCES[0]}/ffmpeg-{release}/ffmpeg-lgpl-{release}-{TRIPLE}.tar.gz"
        try:
            with urllib.request.urlopen(url, timeout=300) as response, archive.open("wb") as f:
                shutil.copyfileobj(response, f, 1 << 20)
        except urllib.error.HTTPError as err:
            if err.code == 404:
                return missing(release, f"{url} answered 404")
            raise
        unpacked = Path(temp) / "archive"
        with tarfile.open(archive) as bundle:
            bundle.extractall(unpacked, filter="data")
        first = next(unpacked.rglob(Path(pins[0][0]).name), None)
        if first is None:
            raise SystemExit(f"the archive has no {pins[0][0]}")
        root = first.parents[len(Path(pins[0][0]).parts) - 1]
        for name, want in pins:
            if not (root / name).is_file() or digest(root / name) != want:
                raise SystemExit(f"{name} does not match backend/app/ffmpeg_record.py; nothing was packed")
        pinned = {name for name, _ in pins}
        libs = root / f"lib-{TRIPLE}"
        shared = sorted(p.relative_to(root).as_posix() for p in libs.iterdir() if p.is_file()) if libs.is_dir() else []
        unrecorded = [name for name in shared if name not in pinned]
        if unrecorded:
            raise SystemExit(f"{', '.join(unrecorded)} {'is' if len(unrecorded) == 1 else 'are'} not in backend/app/ffmpeg_record.py; nothing was packed")
        out.mkdir(parents=True, exist_ok=True)
        for name, _ in pins:
            base = Path(name).name
            program = re.sub(rf"-{TRIPLE}$", "", base)
            if program in ("ffmpeg", "ffprobe"):
                target = out / f"lib{program}.so"
            elif base.endswith(".so"):
                target = out / base
            else:
                raise SystemExit(f"{name} cannot ship in jniLibs: Android packs only files named lib*.so")
            shutil.copy2(root / name, target)
            target.chmod(0o755)
            print(f"{name} -> {target}")
        args.texts.mkdir(parents=True, exist_ok=True)
        for doc in DOCUMENTS:
            if (root / doc).is_file():
                shutil.copy2(root / doc, args.texts / doc)
        (args.texts / "RELEASE").write_text(release + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
