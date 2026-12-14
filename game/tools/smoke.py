"""Run the desktop client and verify that this run produced fresh frames."""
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


def native():
    exe = ROOT / "data/target/debug/flatspell"
    transcript = LOGS / "native-test.log"
    started = time.time()
    with transcript.open("w") as out:
        result = subprocess.run(
            [exe, "--smoke"], cwd=ROOT, stdout=out, stderr=subprocess.STDOUT, timeout=330,
            env=dict(os.environ, RUST_LOG="info,wgpu=error,naga=warn"),
        )
    log = transcript.read_text()
    if result.returncode or "FLATSPELL won" not in log or "FLATSPELL buddy=joined" not in log or "panic" in log:
        sys.exit(log[-3500:] + f"\nDesktop replay failed. See {transcript}")
    for label in [
        "bedroom", "stats", "paused", "jump", "sofa", "buddy", "lounge", "kitchen",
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
            env=dict(os.environ, RUST_LOG="info,wgpu=error,naga=warn"),
        )
        log = transcript.read_text()
        if result.returncode or "FLATSPELL won" not in log or "FLATSPELL buddy=joined" not in log:
            sys.exit(log[-3500:] + f"\nPackaged replay failed. See {transcript}")
        final_frame = Path(work) / "logs/native-won.png"
        if final_frame.stat().st_size < 20_000:
            sys.exit("Missing final frame in packaged build")
        shutil.copyfile(final_frame, LOGS / "app-won.png")
    print("Packaged build completed the three-room replay.")


if __name__ == "__main__":
    {"native": native, "packaged": packaged}[sys.argv[1]]()
