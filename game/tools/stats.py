"""Read a single local Bevy Remote snapshot or test it against the replay."""
import http.client
from itertools import groupby
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PORT = 15702
REQUEST = json.dumps({
    "jsonrpc": "2.0",
    "id": 1,
    "method": "world.get_resources",
    "params": {"resource": "flatspell::debug::Stats"},
})


def read():
    connection = http.client.HTTPConnection("127.0.0.1", PORT, timeout=2)
    try:
        connection.request("POST", "/", body=REQUEST, headers={"Content-Type": "application/json"})
        response = connection.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Bevy Remote returned HTTP {response.status}")
        reply = json.load(response)
        if "error" in reply:
            raise RuntimeError(reply["error"]["message"])
        return reply["result"]["value"]
    finally:
        connection.close()


def check():
    from smoke import ROOMS, check_replay

    path = ROOT / "logs/remote-test.log"
    exe = ROOT / "data/target/debug/flatspell"
    with tempfile.TemporaryDirectory(dir=ROOT / "logs") as work, path.open("w") as log:
        (Path(work) / "logs").mkdir()
        with subprocess.Popen([exe, "--smoke"], cwd=work, stdout=log, stderr=subprocess.STDOUT,
                              env=dict(os.environ, FLATSPELL_SAVE_DIR=work,
                                       RUST_LOG="info,wgpu=error,naga=warn")) as game:
            start = time.monotonic()
            snapshots = []
            try:
                while game.poll() is None and time.monotonic() - start < 330:
                    try:
                        data = read()
                        if data["room"] and data["tick"] > 0:
                            snapshots.append(data)
                    except (OSError, http.client.HTTPException):
                        pass  # It takes a few frames for the HTTP server to start.
                    time.sleep(0.04)
                game.wait(timeout=5)
            finally:
                if game.poll() is None:
                    game.terminate()
            check_replay(game, path.read_text(), path)
    # Practice now visits the same ten doors in order. Sample well past
    # each short retry so a lost connection during F8 cannot pass.
    replay = [s for s in snapshots if s["tick"] >= 600]
    rooms = tuple(room for room, _ in groupby(s["room"] for s in replay))
    if rooms != ROOMS or not all(0 < s["hp"] <= 5 for s in snapshots):
        sys.exit(f"Expected healthy players and changing rooms, received {rooms}. See {path}")
    if not any(not s["buddy"] for s in replay) or not any(
            s["room"] == ROOMS[-1] and s["buddy"] for s in replay):
        sys.exit(f"Did not see Buddy join and reach Orbit. See {path}")
    print(f"Bevy Remote passed with {len(snapshots)} live snapshots across {rooms}")


if __name__ == "__main__":
    if sys.argv[1:] == ["test"]:
        check()
    else:
        try:
            print(json.dumps(read(), indent=2))
        except (OSError, http.client.HTTPException) as error:
            sys.exit(f"Start make debug in another terminal first. {error}")
