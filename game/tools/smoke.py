"""Run the desktop client and verify that this run produced fresh frames."""
from contextlib import contextmanager
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from bundle import BUNDLE, PROGRAM

ROOT = Path(__file__).resolve().parents[2]
LOGS = ROOT / "logs"
ROOMS = (
    "Bedroom", "Lounge", "Kitchen", "Bathroom", "Balcony",
    "Clockwork", "Vinyl", "Kettle", "Lagoon", "Orbit",
)
STAGE_FRAMES = ("jump", *(room.lower() for room in ROOMS[1:]))
FRAMES = (
    "title", "title-saved", "notes", "controls", "rooms", "rooms-dream", "practice", "files", "confirm",
    "bedroom", "swap", "stats", "paused", "sofa", "buddy", *STAGE_FRAMES,
    "tap-warning", "tap-flow", "tap-safe", "rail", "rail-bounds", "tap-bounds",
    "enemy-warn", "enemy-hunt", "enemy-dodge", "die", "missile", "upcast", "slide", "slam", "spring", "chest", "treasure", "door", "won",
)


def run(exe, cwd, out, saves, *args):
    return subprocess.run(
        [exe, "--smoke", *args], cwd=cwd, stdout=out, stderr=subprocess.STDOUT, timeout=330,
        env=dict(os.environ, RUST_LOG="info,wgpu=error,naga=warn", FLATSPELL_SAVE_DIR=saves),
    )


@contextmanager
def scene(exe, prefix, name, labels):
    # A separate process keeps the normal replay, previews and relaunch save intact.
    transcript = LOGS / f"{prefix}-{name}.log"
    with tempfile.TemporaryDirectory(dir=LOGS) as temp:
        work = Path(temp)
        (work / "logs").mkdir()
        with transcript.open("w") as out:
            result = run(exe, work, out, work, f"--{name}")
        log = transcript.read_text()
        if result.returncode or "panic" in log:
            sys.exit(log[-3500:] + f"\n{name} failed. See {transcript}")
        yield work, log, transcript
        for label in labels:
            frame = work / "logs" / f"native-{label}.png"
            if not frame.is_file() or frame.stat().st_size < 20_000:
                sys.exit(f"Missing or blank {label} capture. See {transcript}")
            shutil.copyfile(frame, LOGS / f"{prefix}-{label}.png")


def sneak(exe, prefix):
    labels = ("still", "reach", "step", "stop", "run", "slide", "low", "under", "clear")
    with scene(exe, prefix, "sneak", ["sneak-" + name for name in labels]) as (_, log, transcript):
        if ("FLATSPELL sneak verified" not in log
                or not all(f"FLATSPELL sneak={name} " in log for name in labels)):
            sys.exit(f"Missing crouch or slide transition. See {transcript}")
    print(f"Both characters sneaked, cleared the arc at full health and held the slide. See logs/{prefix}-sneak*.png")


def climbs(exe=ROOT / "data/target/debug/flatspell", prefix="native"):
    for view in ("small", "large"):
        name = f"climb-{view}"
        labels = ("edge", "rise", "swap", "flag", "return")
        with scene(exe, prefix, name, [f"{name}-{at}" for at in labels]) as (_, log, transcript):
            if (f"FLATSPELL {name} verified" not in log
                    or not all(f"FLATSPELL {name}={at} " in log for at in labels)):
                sys.exit(f"Missing climb checkpoint. See {transcript}")
    print("Verified lift, airborne swap, checkpoint and descent at 480×270 and 1920×1080.")


def melee(exe, prefix):
    with scene(exe, prefix, "melee", ("strike", "strike-up", "strike-down")) as (_, log, transcript):
        moves = re.findall(r"FLATSPELL melee=(\w+) direction=(\w+)", log)
        expected = [("Richie", "Forward"), ("Iulia", "Up"), ("Iulia", "Down")]
        if moves != expected or "FLATSPELL melee verified" not in log:
            sys.exit(f"Unexpected strike sequence {moves}. See {transcript}")
    print(f"Both spells recharged and all three strikes completed. See logs/{prefix}-strike*.png")


def talk(exe, prefix):
    with scene(exe, prefix, "talk", ("talk", "talk-next")) as (work, log, transcript):
        turns = [
            f"Bedroom line={n}/5 speaker={speaker}"
            for n, speaker in enumerate(("Iulia", "Richie", "Iulia", "Richie", "Iulia"), 1)
        ]
        observed = re.findall(r"FLATSPELL talk=(closed|Bedroom line=\d+/\d+ speaker=\w+(?= tick=\d+))", log)
        if ("FLATSPELL dialogue verified" not in log
                or observed != [*turns, "closed", *turns[:2], "closed"]):
            sys.exit(log[-3500:] + f"\nDialogue proof failed. See {transcript}")
        if any((work / name).exists() for name in ("save.json", "backup.json")):
            sys.exit("Bedroom practice wrote a campaign save")
    print(f"Dialogue completed and skipped. See logs/{prefix}-talk*.png")


def opening(exe, prefix):
    count = len(json.loads((ROOT / "game/opening.json").read_bytes())["beats"])
    labels = [f"intro-{n}" for n in range(1, count + 1)] + ["intro-play"]
    with scene(exe, prefix, "opening", labels) as (work, log, transcript):
        for marker in (
            f"intro=1/{count}", "intro_paused=true", "intro_paused=false",
            "intro_still=true", "intro_still=false", "intro_end=title",
            *(f"intro={n}/{count}" for n in range(1, count + 1)),
            "intro_end=play", "playing=Bedroom practice=false", "opening verified",
        ):
            _, found, log = log.partition(f"FLATSPELL {marker}")
            if not found:
                sys.exit(f"Missing or out-of-order {marker}. See {transcript}")
        state = json.loads((work / "save.json").read_bytes())["state"]
        if state["room"] != 0 or state["tick"] != 0 or (work / "backup.json").exists():
            sys.exit(f"Expected one fresh Bedroom save after the opening. See {transcript}")
    print(f"Opening preview skipped and New game completed. See logs/{prefix}-intro*.png")


def check_save(folder):
    save = (folder / "save.json").read_bytes()
    state = json.loads(save)["state"]
    if state["room"] != 0 or state["tick"] == 0 or (folder / "backup.json").read_bytes() != save:
        sys.exit("Expected a paused Bedroom save unchanged by practice and replay")
    return state["tick"]


def check_replay(result, log, transcript, *, fidelity=False):
    # Practice retries also log room changes. Only count doors after F8.
    before, _, replay = log.partition("FLATSPELL replay")
    retries = re.findall(r"FLATSPELL practice_retry=(\w+) tick=4\b", before)
    # Title previews both stages. The practice run switches once, after Balcony.
    stages = re.findall(r"FLATSPELL stage=(\d+)\b", before)
    route = re.findall(r"FLATSPELL (room=\w+|buddy=joined|fast_forward=\d+|dead|won|stars_collected=\d+)\b", replay)
    expected = [f"room={room}" for room in ROOMS]
    expected.insert(2, "buddy=joined")
    if not fidelity:
        expected.insert(expected.index("room=Bathroom") + 1, "fast_forward=4")
    expected.extend(("won", "stars_collected=30"))
    captures = re.findall(r"FLATSPELL stage_frame=(\w+) room=(\w+) tick=\d+ ", replay)
    if (result.returncode or "panic" in log or tuple(retries) != ROOMS or stages != ["2", "1", "2"]
            or route != expected or captures != list(zip(STAGE_FRAMES, ROOMS, strict=True))):
        sys.exit(f"{log[-3500:]}\nReplay failed. Stages {stages}, retries {retries}, "
                 f"route {route}, frames {captures}. See {transcript}")
    return before


def native():
    exe = ROOT / "data/target/debug/flatspell"
    transcript = LOGS / "native-test.log"
    started = time.time()
    with tempfile.TemporaryDirectory(dir=LOGS) as folder, transcript.open("w") as out:
        result = run(exe, ROOT, out, folder)
        if not result.returncode:
            check_save(Path(folder))
    log = transcript.read_text()
    before_replay = check_replay(result, log, transcript)
    if before_replay.count("FLATSPELL active=") != 1 or "FLATSPELL active=Iulia" not in before_replay:
        sys.exit("Expected one Q swap to Iulia before replay")
    expected = (LOGS / "encounter-replay.txt").read_text().splitlines()
    if not expected or re.findall(r"FLATSPELL enemies=([0-9a-f-]+)", log) != expected:
        sys.exit(f"Native encounter sequence differs from simulation. See {transcript}")
    print(f"Native replay matched all {len(expected)} enemy state samples")
    for label in FRAMES:
        frame = LOGS / f"native-{label}.png"
        if not frame.is_file() or frame.stat().st_mtime < started or frame.stat().st_size < 20_000:
            sizes = {f.name: f.stat().st_size for f in LOGS.glob("native-*.png")}
            sys.exit(f"{log[-4500:]}\nFrames: {sizes}\nMissing or blank capture: {frame}")
    subprocess.run(["node", "game/art/check-frames.mjs"], cwd=ROOT, check=True)
    print("Retried all ten rooms, then collected 30 stars across both stages. See logs/native-*.png")
    talk(exe, "native")
    opening(exe, "native")
    melee(exe, "native")
    sneak(exe, "native")
    climbs()


def fidelity():
    from native_fidelity import report

    label = sys.argv[2]
    if not re.fullmatch("[a-zA-Z0-9_-]+", label):
        sys.exit("Use a simple run label such as before or after")
    # Make passes the prerequisite it actually built, independent of the label.
    profile = {"build": "debug", "release": "release"}[sys.argv[3]]
    exe = ROOT / "data/target" / profile / "flatspell"
    if label in ("lite", "release-lite", "full", "release-full"):
        os.environ.setdefault("FLATSPELL_QUALITY", label.removeprefix("release-"))
    requested = os.environ.get("FLATSPELL_QUALITY", "auto")
    if requested not in ("auto", "full", "lite"):
        sys.exit("FLATSPELL_QUALITY must be auto, full or lite")
    for size in ("1920x1080", "960x540"):
        output = LOGS / "fidelity" / label / f"native-{size}"
        output.mkdir(parents=True, exist_ok=True)
        transcript = output / "run.log"
        with tempfile.TemporaryDirectory(dir=LOGS) as temp:
            work = Path(temp)
            frames = work / "logs"
            frames.mkdir()
            with transcript.open("w") as out:
                result = run(exe, work, out, work, f"--fidelity={size}")
            log = transcript.read_text()
            check_replay(result, log, transcript, fidelity=True)
            check_save(work)
            report(frames, output, size, FRAMES, log, profile, requested)


def packaged():
    # An empty working directory proves nothing depends on checkout-relative assets.
    transcript = LOGS / "app-test.log"
    with tempfile.TemporaryDirectory(dir=LOGS) as work, transcript.open("w") as out:
        (Path(work) / "logs").mkdir()
        result = run(BUNDLE / PROGRAM, work, out, work)
        log = transcript.read_text()
        check_replay(result, log, transcript)
        for label in ("title-saved", "rooms", "rooms-dream", "bedroom", *STAGE_FRAMES, "won"):
            frame = Path(work) / f"logs/native-{label}.png"
            if not frame.is_file() or frame.stat().st_size < 20_000:
                sys.exit(f"Missing {label} frame in packaged build")
            shutil.copyfile(frame, LOGS / f"app-{label}.png")
        tick = check_save(Path(work))
        second = run(BUNDLE / PROGRAM, work, out, work)
        relaunched = transcript.read_text()[len(log):]
        check_replay(second, relaunched, transcript)
        if f"FLATSPELL restored tick={tick}" not in relaunched:
            sys.exit(f"Packaged app could not resume its save. See {transcript}")
        print(f"Packaged app restored the exact saved tick ({tick}) on relaunch.")
    print("Packaged build completed the ten-room replay.")
    talk(BUNDLE / PROGRAM, "app")
    opening(BUNDLE / PROGRAM, "app")
    melee(BUNDLE / PROGRAM, "app")
    sneak(BUNDLE / PROGRAM, "app")
    climbs(BUNDLE / PROGRAM, "app")


if __name__ == "__main__":
    {
        "native": native, "packaged": packaged, "fidelity": fidelity, "climbs": climbs,
        "intro": lambda: opening(ROOT / "data/target/debug/flatspell", "native"),
    }[sys.argv[1]]()
