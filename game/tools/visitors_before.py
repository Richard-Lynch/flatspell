"""Build the pre-visitor game from local history with just the native capture hook."""
from io import BytesIO
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]
BASE = "81f7125a051028956a8c4db943dbac268caa3591"  # v0.1.9, #62


def insert_after(file, marker, extra):
    source = file.read_text()
    if source.count(marker) != 1:
        raise ValueError(f"Unexpected baseline source: {file}")
    file.write_text(source.replace(marker, marker + extra))


def capture(scratch):
    print(f"Capturing Flatspell baseline {BASE}", flush=True)
    archive = subprocess.check_output(
        ["git", "archive", "--format=zip", BASE, "project.mk", "game"], cwd=ROOT)
    with ZipFile(BytesIO(archive)) as files:
        files.extractall(scratch)
    (scratch / "game/art/node_modules").symlink_to(ROOT / "game/art/node_modules",
                                                  target_is_directory=True)

    # The browser needs no instrumentation. Share exactly the same native
    # camera and keyboard driver as the current game, without copying game code.
    src = scratch / "game/src"
    shutil.copyfile(ROOT / "game/src/smoke/visitors.rs", src / "smoke/visitors.rs")
    insert_after(src / "smoke.rs", "pub mod talk;\n", "pub mod visitors;\n")
    insert_after(src / "main.rs", "            smoke::talk::install(&mut app);\n",
                 '        } else if std::env::args().any(|arg| arg == "--visitors") {\n'
                 "            smoke::visitors::install(&mut app);\n")

    # Use the archived build recipes and this checkout's tools. Share Cargo
    # intermediates only. Both final binaries and the site stay in scratch.
    cargo_home = Path(os.environ["CARGO_HOME"]).resolve()
    rustup_home = Path(os.environ["RUSTUP_HOME"]).resolve()
    make = ["make", "-f", "project.mk", f"CARGO_HOME={cargo_home}",
            f"RUSTUP_HOME={rustup_home}", f"CARGO_TARGET_DIR={scratch}/data/target"]
    for target, cache in (("build", "target"), ("web", "web-target")):
        subprocess.run([*make, f"CARGO_BUILD_BUILD_DIR={(ROOT / 'data' / cache).resolve()}", target],
                       cwd=scratch, check=True)

    subprocess.run(["make", "test-visitors", "VISITOR_BASELINE=1",
                    f"VISITOR_EXE={scratch}/data/target/debug/flatspell",
                    f"VISITOR_SITE={scratch}/data/site"], cwd=ROOT, check=True)


if __name__ == "__main__":
    logs = ROOT / "logs"
    logs.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=logs, prefix="visitors-before-") as directory:
        capture(Path(directory))
