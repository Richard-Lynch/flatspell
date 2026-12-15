"""Test the contract on an isolated installation, including a second server process."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
import shutil
from http.client import HTTPConnection
from pathlib import Path
import tempfile
import subprocess
import sys

from deploy import DATA, HOST, require
import storage


def client(port):
    def request(method, path="/api/save", body=None, status=200, **headers):
        conn = HTTPConnection(HOST, port, timeout=10)
        try:
            config = {"X-Flatspell-Request":"local", "Origin":f"http://{HOST}:{port}",
                      "Content-Type":"application/json"}
            conn.request(method, path, body=body, headers={**config, **headers})
            result = conn.getresponse()
            data = result.read()
            require(result.status in (status if isinstance(status, tuple) else (status,)), f"{method} {path} got {result.status}, wanted {status}"
                    + (f" {data[:100]!r}" if result.status >= 500 else ""))
            require("no-store" in result.getheader("Cache-Control", ""), "Cacheable save response")
            return data, result.getheader("ETag")
        finally:
            conn.close()
    return request


def probe_slot(port, first, second):
    request = client(port)
    request("GET", status=204)
    request("GET", "/api/save/backup", status=204)
    request("GET", status=403, **{"X-Flatspell-Request": ""})
    request("GET", status=403, Origin="https://example.invalid")
    request("GET", status=403, **{"Sec-Fetch-Site": "cross-site"})
    request("GET", "/api/save/dev", status=404)
    request("GET", "/starter.sqlite3", status=404)
    request("GET", "/data/private/flatspell.sqlite3", status=404)
    request("PUT", body=first, status=428)
    initial = {"If-None-Match": "*"}
    request("PUT", body=first, status=415, **initial, **{"Content-Type":"text/plain"})
    request("PUT", body=first, status=403, Origin="https://example.invalid", **initial)
    request("PUT", body=first, status=412, **{"If-Match":'"stale"'})
    for payload in (b"", b"\xff", b"[]", b"{}", b"null", first[:30]):
        request("PUT", body=payload, status=422, **initial)
    request("PUT", body=b"x"*65537, status=413, **initial)
    request("GET", status=204)
    # A real browser writes the first revision from a native file. The second
    # browser below starts with no local data, just like a different profile.
    env = dict(os.environ, FLATSPELL_TEST_ORIGIN=f"http://{HOST}:{port}")
    subprocess.run(["node", "game/art/test-slot.mjs", "first"], env=env, check=True)
    _, a = request("GET")
    require(a and request("GET") == (first, a), "Initial upload did not round-trip exactly")
    request("PUT", body=second, status=412, **initial)
    request("GET", "/api/save/backup", status=204)
    matching = {"If-Match": a}
    _, same = request("PUT", body=first, status=204, **matching)
    require(a == same, "An identical upload rotated the slot")
    forged = json.loads(first)
    forged["checksum"] ^= 1
    request("PUT", body=json.dumps(forged).encode(), status=422, **matching)
    require(request("GET") == (first, a), "Invalid save modified the slot")
    def compete():
        return request("PUT", body=second, status=(204, 412), **matching)[1]

    with ThreadPoolExecutor(max_workers=2) as workers:
        tries = [workers.submit(compete) for _ in range(2)]
        results = [future.result() for future in tries]
    require(results.count(None) == 1, "Two writers replaced the same revision")
    b = next(tag for tag in results if tag)
    require(b and b != a, "Expected a fresh revision")
    request("PUT", body=first, status=412, **matching)
    require(request("GET") == (second, b), "Stale writer changed the current slot")
    require(request("GET","/api/save/backup") == (first, a), "Unexpected previous slot")
    print("Verified local save validation, origin checks, optimistic concurrency and backup.")
    return (second, b), (first, a)


def verify_restart(port, state):
    request = client(port)
    require((request("GET"), request("GET","/api/save/backup")) == state,
            "Slots changed across a restart")
    print("Both SQLite snapshots and revisions survived a service restart.")


def check_storage():
    with tempfile.TemporaryDirectory(dir=DATA) as tmp:
        old = Path(tmp) / "flatspell.sqlite3"
        reference = Path(tmp) / "reference.sqlite3"
        shutil.copyfile(storage.SEED, reference)
        for link in (old.hardlink_to, old.symlink_to):
            link(reference)
            try:
                storage.seed(old)
            except ValueError:
                require(reference.read_bytes() == storage.SEED.read_bytes(), "Touched the linked starter")
            else:
                raise AssertionError("Accepted a linked private database")
            finally:
                old.unlink()
        old.write_bytes(b"not a database")
        try:
            storage.seed(old)
        except storage.sqlite3.DatabaseError:
            require(old.read_bytes() == b"not a database", "Damaged file was modified")
        else:
            raise AssertionError("Accepted invalid SQLite")
        old.unlink()
        storage.seed(old)
        with storage.database(old) as conn, conn:
            conn.execute("PRAGMA user_version=99")
        stale = old.read_bytes()
        try:
            storage.seed(old)
        except ValueError:
            require(old.read_bytes() == stale, "Unknown version was modified")
        else:
            raise AssertionError("Accepted an unknown database")


def interrupt_writer(private):
    # Stop a separate process inside an uncommitted transaction to test recovery.
    program = """
import os, sqlite3, sys
db = sqlite3.connect(sys.argv[1])
db.execute('PRAGMA cache_size=1')
db.execute('BEGIN IMMEDIATE')
db.execute("UPDATE saves SET payload=zeroblob(32000)")
db.execute("DELETE FROM settings")
os._exit(17)
"""
    path = Path(private) / "flatspell.sqlite3"
    result = subprocess.run([sys.executable, "-c", program, str(path)], timeout=8, check=False)
    require(result.returncode == 17 and path.with_name(path.name + "-journal").is_file(),
            "Expected a rollback journal")
    print("Interrupted a test writer before its commit.")


def check_recovery(start, live, private, state):
    # Recreate files between launches. Writing through the host while Docker
    # has the SQLite bind mount open can race journal propagation on macOS.
    path = Path(private) / "flatspell.sqlite3"
    (current, revision), (backup, tag) = state
    # Neither an old route layout nor a previous victory may change the
    # user's bytes or rotate the backup when read or uploaded unchanged.
    fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures"
    for name, room, tick in [
        ("lounge-0.1.15.json", 1, 555),
        ("kitchen-0.1.16.json", 3, 0),
        ("balcony-0.1.17.json", 5, 0),
    ]:
        legacy = (fixtures / name).read_bytes().rstrip()
        with storage.database(path) as db, db:
            db.execute("UPDATE saves SET payload=? WHERE slot='current'", (legacy,))
        with start(live, private) as port:
            request = client(port)
            upgraded, token = request("GET")
            require(token == revision and json.loads(upgraded)["layout"] != json.loads(legacy)["layout"],
                    "Expected an in-memory layout upgrade")
            position = json.loads(upgraded)["state"]
            require((position["room"], position["tick"]) == (room, tick),
                    "The upgraded save resumed at the wrong door or tick")
            for same in (upgraded, legacy):
                _, unchanged = request("PUT", body=same, status=204, **{"If-Match": revision})
                require(unchanged == revision and request("GET") == (upgraded, revision),
                        "Uploading the same progress changed its revision")
                require(request("GET", "/api/save/backup") == (backup, tag),
                        "Uploading migrated progress displaced the older backup")
        with storage.database(path) as db, db:
            require(db.execute("SELECT payload FROM saves WHERE slot='current'").fetchone()[0] == legacy,
                    "An unchanged save rewrote the original file")
            db.execute("UPDATE saves SET payload=? WHERE slot='current'", (current,))
    print("Legacy and upgraded uploads preserved both SQLite slots and revisions.")

    for key, clean in [("current", current), ("backup", backup)]:
        with storage.database(path) as db, db:
            db.execute("UPDATE saves SET payload=? WHERE slot=?", (b"{}",key))
        with start(live, private) as port:
            request = client(port)
            if key == "current":
                request("GET", status=422)
                request("PUT", body=backup, status=409, **{"If-Match": revision})
                require(request("GET","/api/save/backup") == (backup, tag), "Lost readable backup")
            else:
                request("GET","/api/save/backup", status=422)
                require(request("GET") == (current, revision), "Lost readable current slot")
        with storage.database(path) as db, db:
            db.execute("UPDATE saves SET payload=? WHERE slot=?", (clean,key))
    print("Both slots remain independently recoverable.")


def degraded(port):
    request = client(port)
    info = json.loads(request("GET", "/api/health")[0])
    require(not info["storage"], "Incompatible server still advertised storage")
    request("GET", status=503)
    request("GET","/api/save/backup", status=503)
    request("PUT", body=b"{}", status=503, **{"If-None-Match":"*"})
    for route in ("/", "/art/"):
        require(len(request("GET", route)[0]) > 1024, "Lost the game or the viewer")
    print("Game and art book available with the optional slot offline.")
