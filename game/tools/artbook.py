"""Derive the list of publishable drawings from the same manifest as the game."""
from hashlib import file_digest
import json
import re
from pathlib import Path
import secrets
import shutil
import tempfile

TYPES = {
    ".html": "text/html; charset=utf-8",
    ".json": "application/json",
    ".svg": "image/svg+xml",
    ".png": "image/png",
}


def slug(value):
    if not re.fullmatch("[a-z][a-z0-9-]*", value):
        raise ValueError(f"Invalid art name {value}")
    return value


def files(manifest):
    yield "index.html"
    yield "atlas.json"
    for sheet in manifest["sheets"]:
        stem = slug(sheet["file"].removesuffix(".png"))
        if sheet["file"] != stem + ".png":
            raise ValueError("Expected a PNG sheet")
        yield stem + ".png"
        yield stem + ".svg"
        folder = "props" if stem == "props" else "actors"
        for frame in sheet["frames"]:
            yield f"{folder}/{slug(frame['name'])}.png"
    for panels in manifest["panels"]:
        for name in panels:
            yield slug(name) + ".png"
            yield name + ".svg"


def regular(root, name):
    path = root / name
    if (root.is_symlink() or path.parent.is_symlink() or path.is_symlink()
            or not path.is_file() or not path.stat().st_size):
        raise ValueError(f"Missing or unsafe art export {name}")
    return path


def inventory(root):
    raw = regular(root, "atlas.json").read_bytes()
    if raw.strip() not in regular(root, "index.html").read_bytes():
        raise ValueError("Stale embedded art manifest. Run make art-export")
    result = {}
    for name in files(json.loads(raw)):
        if name in result:
            raise ValueError(f"Duplicate art export {name}")
        with regular(root, name).open("rb") as stream:
            result[name] = file_digest(stream, "sha256").hexdigest()
    return result


def stage(root, output, expected):
    output.mkdir()
    for name in expected:
        (output / name).parent.mkdir(exist_ok=True)
        shutil.copyfile(regular(root, name), output / name)
    if inventory(output) != expected:
        raise ValueError("The art book changed while staging")


def path_for(folder, release):
    name = release.get("art_folder", "art")
    if not re.fullmatch(r"art(?:-[a-f0-9]{16})?", name):
        raise ValueError("Invalid art book directory")
    return folder / name


def publish(source, folder, release, previous):
    """Keep the four-file web path stable for already running game-only listeners."""
    if previous and previous[1] == folder and "art_folder" in previous[0]:
        release["art_folder"] = previous[0]["art_folder"]
    dest = path_for(folder, release)
    if dest.exists() or dest.is_symlink():
        try:
            if inventory(dest) == release["art"]:
                return
        except (OSError, ValueError, KeyError, TypeError):
            pass
        # An older export can be in use. Keep it intact until after the
        # atomic switch, including when repairing a damaged book in place.
        release["art_folder"] = "art-" + secrets.token_hex(8)
        dest = path_for(folder, release)
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        staging = Path(tmp) / "art"
        stage(source, staging, release["art"])
        staging.rename(dest)
