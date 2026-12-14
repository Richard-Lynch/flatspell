"""Package the release executable and the four-file browser distribution."""
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "data/dist"
MAC = sys.platform == "darwin"
BUNDLE = OUT / ("Flatspell.app" if MAC else "Flatspell")
PROGRAM = "Contents/MacOS/Flatspell" if MAC else "flatspell"
WEB = ("index.html", "flatspell.js", "flatspell_bg.wasm", "OFL.txt")
ARCHIVE = OUT / "Flatspell-web.zip"


def native():
    version = tomllib.loads((ROOT / "game/Cargo.toml").read_text())["package"]["version"]
    with tempfile.TemporaryDirectory(dir=OUT) as scratch:
        folder = Path(scratch) / BUNDLE.name
        binary = folder / PROGRAM
        binary.parent.mkdir(parents=True)
        resources = folder / "Contents/Resources" if MAC else folder
        resources.mkdir(exist_ok=True)
        shutil.copy2(ROOT / "data/target/release/flatspell", binary)
        shutil.copy2(ROOT / "game/assets/OFL.txt", resources)
        if MAC:
            plist = {
                "CFBundleExecutable": "Flatspell",
                "CFBundleName": "Flatspell",
                "CFBundleDisplayName": "Flatspell",
                "CFBundleIdentifier": "io.github.richard-lynch.flatspell",
                "CFBundlePackageType": "APPL",
                "CFBundleIconFile": "Star.icns",
                "CFBundleShortVersionString": version,
                "CFBundleVersion": version,
                "NSHighResolutionCapable": True,
                "LSApplicationCategoryType": "public.app-category.games",
            }
            (folder / "Contents/Info.plist").write_bytes(plistlib.dumps(plist))
            subprocess.run(["node", "game/art/icon.mjs", resources / "Star.icns"], cwd=ROOT, check=True)
            subprocess.run(["codesign", "--force", "--sign", "-", folder], check=True)
            subprocess.run(["codesign", "--verify", "--strict", folder], check=True)
        if BUNDLE.is_symlink() or (BUNDLE.exists() and not (BUNDLE / PROGRAM).is_file()):
            sys.exit(f"Unexpected destination {BUNDLE}")
        previous = Path(scratch) / "previous"
        if BUNDLE.exists():
            BUNDLE.rename(previous)
        try:
            folder.rename(BUNDLE)
        except OSError:
            if previous.exists():
                previous.rename(BUNDLE)
            raise
    print(f"Native build in {BUNDLE}")


def web():
    with tempfile.TemporaryDirectory(dir=OUT) as scratch:
        archive = Path(scratch) / ARCHIVE.name
        with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as z:
            for name in WEB:
                z.write(ROOT / "data/site" / name, name)
        with zipfile.ZipFile(archive) as z:
            if z.testzip() or set(z.namelist()) != set(WEB) or not z.read("flatspell_bg.wasm").startswith(b"\0asm"):
                sys.exit("Invalid browser bundle")
            html = z.read("index.html")
            if html != (ROOT / "data/site/index.html").read_bytes() or html.count(b"data:image/png;base64,") != 1:
                sys.exit("Missing or stale tab icon")
        os.replace(archive, ARCHIVE)
    print(f"WebAssembly site in {ARCHIVE}")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    {"native": native, "web": web}[sys.argv[1]]()
