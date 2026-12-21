"""Builds the Android wheels that neither PyPI nor Chaquopy's repository publishes into the folder Gradle's pip reads with
--find-links: FormVFX's own compositing engine (native/fvx-core, Rust with PyO3) and pydantic-core at the version pinned in
backend/requirements_android.txt, both for aarch64-linux-android against Chaquopy's libpython.

  python3 setup/android_wheels.py --ndk "$NDK_HOME" --out android/staged/wheels
"""
import argparse
import base64
import csv
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
REQUIREMENTS = REPO / "backend" / "requirements_android.txt"
CORE = REPO / "native" / "fvx-core"
CHAQUOPY_PYTHON = "3.13.16-0"
TARGET_URL = "https://repo.maven.apache.org/maven2/com/chaquo/python/target/{v}/target-{v}-arm64-v8a.zip"
ABI = "arm64-v8a"
TRIPLE = "aarch64-linux-android"
API = 24


def pinned(name: str) -> str:
    for line in REQUIREMENTS.read_text(encoding="utf-8").splitlines():
        found = re.match(r"\s*([A-Za-z0-9._-]+)\s*==\s*([^\s;#]+)", line)
        if found and re.sub(r"[-_.]+", "-", found.group(1)).lower() == name:
            return found.group(2)
    raise SystemExit(f"{name} is not pinned in {REQUIREMENTS}")


def core_version() -> str:
    return tomllib.loads((CORE / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]


def fetch(url: str, tries: int = 6) -> bytes:
    sources = [url]
    central = "https://repo.maven.apache.org/maven2/"
    if url.startswith(central):
        sources.append("https://maven-central.storage-download.googleapis.com/maven2/" + url[len(central):])
    last = None
    for source in sources:
        for attempt in range(tries):
            try:
                with urllib.request.urlopen(source, timeout=300) as response:
                    return response.read()
            except urllib.error.HTTPError as err:
                last = err
                if err.code not in (429, 500, 502, 503, 504) or attempt == tries - 1:
                    break
                time.sleep(15 * (attempt + 1))
        else:
            continue
        if last is not None and last.code not in (429, 500, 502, 503, 504):
            raise last
    if last is not None:
        raise last
    raise SystemExit(f"could not fetch {url}")


def runtime(work: Path) -> Path:
    folder = work / "chaquopy-target"
    with zipfile.ZipFile(io.BytesIO(fetch(TARGET_URL.format(v=CHAQUOPY_PYTHON)))) as bundle:
        bundle.extractall(folder)
    libs = folder / "jniLibs" / ABI
    if not (libs / "libpython3.13.so").is_file():
        raise SystemExit("Chaquopy's target has no libpython3.13.so for " + ABI)
    return libs


def sdist(name: str, version: str, work: Path) -> Path:
    meta = json.loads(fetch(f"https://pypi.org/pypi/{name}/{version}/json"))
    url = next(u["url"] for u in meta["urls"] if u["packagetype"] == "sdist")
    with tarfile.open(fileobj=io.BytesIO(fetch(url)), mode="r:gz") as archive:
        archive.extractall(work / "src", filter="data")
    return next((work / "src").iterdir())


def android_suffix(wheel: Path, abi3: bool) -> None:
    suffix = ".abi3.so" if abi3 else ".cpython-313-aarch64-linux-android.so"
    with zipfile.ZipFile(wheel) as old:
        items = [(info, old.read(info)) for info in old.infolist()]
    fixed, record_name = [], ""
    for info, data in items:
        name = re.sub(r"\.(cpython-[^/]*|abi3)\.so$", suffix, info.filename)
        if name.endswith(".dist-info/RECORD"):
            record_name = name
            continue
        fixed.append((name, data))
    rows = [(name, "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode(), str(len(data)))
            for name, data in fixed]
    out = io.StringIO()
    csv.writer(out, lineterminator="\n").writerows(rows + [(record_name, "", "")])
    with zipfile.ZipFile(wheel, "w", zipfile.ZIP_DEFLATED) as new:
        for name, data in fixed:
            new.writestr(name, data)
        new.writestr(record_name, out.getvalue())


def toolchain(ndk: Path) -> Path:
    tools = ndk / "toolchains" / "llvm" / "prebuilt" / ("darwin-x86_64" if sys.platform == "darwin" else "linux-x86_64") / "bin"
    if not (tools / f"{TRIPLE}{API}-clang").is_file():
        raise SystemExit(f"no {TRIPLE}{API}-clang in {tools}: is --ndk the NDK folder?")
    return tools


def maturin(source: Path, ndk: Path, work: Path, libs: Path, abi3: bool, extra: list[str]) -> Path:
    tools = toolchain(ndk)
    clang = tools / f"{TRIPLE}{API}-clang"
    config = work / "pyo3.cfg"
    config.write_text("\n".join(["implementation=CPython", "version=3.13", "shared=true", f"abi3={'true' if abi3 else 'false'}", "lib_name=python3.13",
                                 f"lib_dir={libs}", "pointer_width=64", "build_flags=", "suppress_build_script_link_lines=false"]) + "\n",
                      encoding="utf-8")
    env = dict(os.environ, PYO3_CONFIG_FILE=str(config), CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=str(clang),
               CC_aarch64_linux_android=str(clang), CXX_aarch64_linux_android=str(tools / f"{TRIPLE}{API}-clang++"),
               AR_aarch64_linux_android=str(tools / "llvm-ar"), CARGO_TARGET_DIR=str(work / "target"))
    built = work / "wheels"
    subprocess.run([sys.executable, "-m", "maturin", "build", "--release", "--target", TRIPLE, "-i", "python3.13", "-o", str(built), *extra],
                   cwd=source, env=env, check=True)
    wheel = next(built.glob("*.whl"))
    android_suffix(wheel, abi3)
    return wheel


def have(out: Path, stem: str, version: str) -> Path | None:
    found = list(out.glob(f"{stem}-{version}-*android*{ABI.replace('-', '_')}.whl"))
    return found[0] if found else None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ndk", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    wanted = {"pydantic_core": pinned("pydantic-core"), "fvx_core": core_version()}
    missing = {stem: v for stem, v in wanted.items() if not have(out, stem, v)}
    for stem in sorted(set(wanted) - set(missing)):
        print(f"{stem} {wanted[stem]}: already built")
    if not missing:
        return 0
    with tempfile.TemporaryDirectory(prefix="formvfx-android-wheels-") as temp:
        work = Path(temp)
        libs = runtime(work)
        if "pydantic_core" in missing:
            source = sdist("pydantic-core", missing["pydantic_core"], work / "pydantic")
            wheel = maturin(source, args.ndk, work / "pydantic", libs, False, [])
            shutil.copy2(wheel, out / wheel.name)
            print(f"pydantic-core {missing['pydantic_core']}: built {wheel.name}")
        if "fvx_core" in missing:
            (work / "core").mkdir()
            wheel = maturin(CORE, args.ndk, work / "core", libs, True, ["--features", "python"])
            shutil.copy2(wheel, out / wheel.name)
            print(f"fvx-core {missing['fvx_core']}: built {wheel.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
