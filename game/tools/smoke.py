"""Run the desktop client and verify that this run produced fresh frames."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from bundle import BUNDLE, PROGRAM

ROOT = Path(__file__).resolve().parents[2]
LOGS = ROOT / "logs"


def check_save(folder):
    save = (folder / "save.json").read_bytes()
    state = json.loads(save)["state"]
    if state["room"] != 0 or state["tick"] == 0 or (folder / "backup.json").read_bytes() != save:
        sys.exit("Expected a paused Bedroom save unchanged by practice and replay")
    return state["tick"]


def native():
    exe = ROOT / "data/target/debug/flatspell"
    transcript = LOGS / "native-test.log"
    started = time.time()
    with tempfile.TemporaryDirectory(dir=LOGS) as folder, transcript.open("w") as out:
        result = subprocess.run(
            [exe, "--smoke"], cwd=ROOT, stdout=out, stderr=subprocess.STDOUT, timeout=330,
            env=dict(os.environ, RUST_LOG="info,wgpu=error,naga=warn", FLATSPELL_SAVE_DIR=folder),
        )
        if not result.returncode:
            check_save(Path(folder))
    log = transcript.read_text()
    if result.returncode or "FLATSPELL won" not in log or "FLATSPELL buddy=joined" not in log or "panic" in log:
        sys.exit(log[-3500:] + f"\nDesktop replay failed. See {transcript}")
    before_replay = log.split("FLATSPELL replay", 1)[0]
    if before_replay.count("FLATSPELL active=") != 1 or "FLATSPELL active=Iulia" not in before_replay:
        sys.exit("Expected one Q swap to Iulia before replay")
    for label in [
        "title", "notes", "controls", "rooms", "practice", "files", "confirm", "bedroom", "swap", "stats", "paused", "jump", "sofa", "buddy", "lounge", "kitchen",
        "die", "missile", "upcast", "slide", "slam", "spring", "chest", "treasure", "door", "won",
    ]:
        frame = LOGS / f"native-{label}.png"
        if not frame.is_file() or frame.stat().st_mtime < started or frame.stat().st_size < 20_000:
            sizes = {f.name: f.stat().st_size for f in LOGS.glob("native-*.png")}
            sys.exit(f"{log[-4500:]}\nFrames: {sizes}\nMissing or blank capture: {frame}")
    subprocess.run(["node", "game/art/check-frames.mjs"], cwd=ROOT, check=True)
    print("Desktop replay won. See logs/native-*.png")


def packaged():
    # An empty working directory proves nothing depends on checkout-relative assets.
    transcript = LOGS / "app-test.log"
    with tempfile.TemporaryDirectory(dir=LOGS) as work, transcript.open("w") as out:
        (Path(work) / "logs").mkdir()
        result = subprocess.run(
            [BUNDLE / PROGRAM, "--smoke"], cwd=work, stdout=out, stderr=subprocess.STDOUT, timeout=330,
            env=dict(os.environ, RUST_LOG="info,wgpu=error,naga=warn", FLATSPELL_SAVE_DIR=work),
        )
        log = transcript.read_text()
        if result.returncode or "FLATSPELL won" not in log or "FLATSPELL buddy=joined" not in log:
            sys.exit(log[-3500:] + f"\nPackaged replay failed. See {transcript}")
        final_frame = Path(work) / "logs/native-won.png"
        if final_frame.stat().st_size < 20_000:
            sys.exit("Missing final frame in packaged build")
        shutil.copyfile(final_frame, LOGS / "app-won.png")
        tick = check_save(Path(work))
        second = subprocess.run(
            [BUNDLE / PROGRAM, "--smoke"], cwd=work, stdout=out, stderr=subprocess.STDOUT, timeout=330,
            env=dict(os.environ, RUST_LOG="info,wgpu=error,naga=warn", FLATSPELL_SAVE_DIR=work),
        )
        if second.returncode or f"FLATSPELL restored tick={tick}" not in transcript.read_text():
            sys.exit(f"Packaged app could not resume its save. See {transcript}")
        print(f"Packaged app restored the exact saved tick ({tick}) on relaunch.")
    print("Packaged build completed the three-room replay.")


if __name__ == "__main__":
    {"native": native, "packaged": packaged}[sys.argv[1]]()
