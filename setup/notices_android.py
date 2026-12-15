"""python3 setup/notices_android.py --site DIR [--ffmpeg DIR] --out FILE: the third-party notices the Android app carries.

The file is THIRD-PARTY-NOTICES.txt (the window's JavaScript packages, the engine's Rust crates and the Python packages
it shares with the desktop app) followed by what only the Android app adds: Chaquopy and the Python runtime it embeds with
the libraries that runtime links, the AndroidX and Kotlin libraries of the app's shell, and the licence of every Python
package installed into the app (read from the wheels' own metadata in DIR).
"""

import argparse
import email
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RULE = "=" * 78
RUNTIME = (
    ("chaquopy", "17.2.0", "MIT", "https://chaquo.com/chaquopy/", "Embeds the Python runtime and runs the engine inside the app."),
    ("cpython", "3.13", "PSF-2.0", "https://www.python.org/", "The Python runtime the engine runs on."),
    ("openssl", "3", "Apache-2.0", "https://www.openssl.org/", "Linked by the Python runtime for ssl and hashlib."),
    ("sqlite", "3", "blessing (public domain)", "https://sqlite.org/", "Linked by the Python runtime for sqlite3."),
    ("bzip2", "1.0.8", "bzip2-1.0.6", "https://sourceware.org/bzip2/", "Linked by the Python runtime for bz2."),
    ("xz", "5.4.6", "0BSD and public domain", "https://tukaani.org/xz/", "Linked by the Python runtime for lzma."),
    ("libffi", "3", "MIT", "https://sourceware.org/libffi/", "Linked by the Python runtime for ctypes."),
    ("androidx", "1", "Apache-2.0", "https://developer.android.com/jetpack/androidx", "The app shell's AppCompat, Activity, Core and WebKit libraries."),
    ("kotlin-stdlib", "2.2.21", "Apache-2.0", "https://kotlinlang.org/", "The app shell is written in Kotlin."),
)


def packages(site: Path) -> list[tuple[str, str, str, str]]:
    out = []
    for meta in sorted(site.glob("*.dist-info/METADATA")):
        msg = email.message_from_string(meta.read_text(encoding="utf-8", errors="replace"))
        licence = msg.get("License-Expression") or msg.get("License") or next((c.split("::")[-1].strip() for c in msg.get_all("Classifier") or [] if c.startswith("License ::")), "see the package")
        texts = [p for p in meta.parent.rglob("*") if p.is_file() and p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))]
        body = "\n\n".join(p.read_text(encoding="utf-8", errors="replace").strip() for p in texts)
        out.append((msg.get("Name") or meta.parent.name, msg.get("Version") or "", licence.splitlines()[0][:120], body))
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--site", required=True, type=Path)
    parser.add_argument("--ffmpeg", type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    parts = [(REPO / "THIRD-PARTY-NOTICES.txt").read_text(encoding="utf-8").rstrip(), "", RULE, "FormVFX for Android: what the Android app adds", RULE, ""]
    for name, version, licence, url, why in RUNTIME:
        parts += [f"runtime: {name} {version}", f"Licence: {licence}", f"Source: {url}", why, ""]
    if args.ffmpeg and (args.ffmpeg / "RELEASE").is_file():
        release = (args.ffmpeg / "RELEASE").read_text(encoding="utf-8").strip()
        url = f"https://github.com/nodemode-dev/formai-binaries/releases/tag/ffmpeg-{release}"
        parts += [f"binary: ffmpeg {release}", "Licence: LGPL-2.1-or-later", f"Source: {url}",
                  "FFmpeg and ffprobe ship in this app as separate programs (lib/arm64/libffmpeg.so and libffprobe.so), never linked into it. "
                  f"They are the LGPL build (--disable-gpl --disable-nonfree) published at {url}, which carries their complete source code; "
                  "you may replace them with your own build of the same release.", ""]
        for doc in ("LGPL-2.1.txt", "THIRD-PARTY-NOTICES.txt"):
            if (args.ffmpeg / doc).is_file():
                parts += [(args.ffmpeg / doc).read_text(encoding="utf-8", errors="replace").strip(), ""]
    for name, version, licence, body in packages(args.site):
        parts += [f"python: {name} {version}", f"Licence: {licence}", "", body or "(the package carries no separate licence file; its licence is named above)", "", "-" * 78, ""]
    args.out.write_text("\n".join(parts) + "\n", encoding="utf-8")
    print(f"{args.out}: {len(parts)} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
