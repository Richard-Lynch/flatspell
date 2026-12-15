"""Package the release executable and the four-file browser distribution."""
from base64 import b64encode
from contextlib import contextmanager
from hashlib import sha256
from html.parser import HTMLParser
import json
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
    history = json.loads((ROOT / "game/releases.json").read_text())
    if not history or history[-1]["version"] != version:
        sys.exit("Release notes disagree with Cargo.toml")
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


class TabIcons(HTMLParser):
    """The book embeds PNG studies as well as the star in the page header."""

    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        if tag == "link":
            link = dict(attrs)
            if "icon" in (link.get("rel") or "").lower().split():
                self.links.append(link.get("href") or "")


def verify_icon(html, icon):
    icons = TabIcons()
    icons.feed(html.decode("utf-8"))
    icons.close()
    prefix = "data:image/png;base64,"
    if len(icons.links) != 1 or not icons.links[0].startswith(prefix) or icons.links[0] == prefix:
        raise ValueError("Missing or duplicate tab icon")
    if icon is None:
        return
    # Compare the actual 32 px Finder entry, including its PNG encoding.
    data = icon.read_bytes()
    i = 8
    while i + 8 <= len(data):
        size = int.from_bytes(data[i+4:i+8], "big")
        if size <= 8 or i + size > len(data):
            break
        if data[i:i+4] == b"icp5":
            if icons.links[0] == prefix + b64encode(data[i+8:i+size]).decode("ascii"):
                return
            break
        i += size
    raise ValueError("Tab icon differs from the 32 px Finder icon")


@contextmanager
def web_archive(site, output, expected=None, icon=None):
    """Finish writing and verifying the ZIP before switching the installed game."""
    with tempfile.TemporaryDirectory(dir=output.parent) as scratch:
        archive = Path(scratch) / output.name
        with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as z:
            for name in WEB:
                z.write(site / name, name)
        with zipfile.ZipFile(archive) as z:
            if set(z.namelist()) != set(WEB) or not z.read("flatspell_bg.wasm").startswith(b"\0asm"):
                raise ValueError("Invalid browser bundle")
            for name in WEB:
                digest = expected[name] if expected else sha256((site / name).read_bytes()).hexdigest()
                if sha256(z.read(name)).hexdigest() != digest:
                    raise ValueError(f"Stale browser bundle member {name}")
            verify_icon(z.read("index.html"), icon)
        previous = Path(scratch) / "previous"
        if output.is_symlink() or (output.exists() and not output.is_file()):
            raise ValueError("Unexpected archive destination")
        if output.exists():
            os.link(output, previous)
        os.replace(archive, output)
        try:
            yield
        except BaseException:
            if previous.exists():
                os.replace(previous, output)
            else:
                output.unlink()
            raise


def web():
    with web_archive(ROOT / "data/site", ARCHIVE):
        print(f"WebAssembly site in {ARCHIVE}")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    {"native": native, "web": web}[sys.argv[1]]()
