"""Isolated integration tests for the local service and read-only installed probe."""
from contextlib import contextmanager
from hashlib import sha256
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import shutil
from socket import socket
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import monotonic, sleep
from uuid import uuid4

import artbook
import test_slots
from deploy import (DATA, HOST, PORT, TYPES, current, git, require, version_dir, web_files,
                    write_atomic)


def validator_image():
    """Exercise the actual Docker build context and final binary before the long browser run."""
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "image"
        subprocess.run(["docker", "build", "--iidfile", str(path),
                        "-f", "game/server/Dockerfile", "game"], check=True)
        image = path.read_text().strip()
    command = ["docker", "run", "--rm", "--network=none", "--read-only", "--cap-drop=ALL",
               "-i", image, "/usr/local/bin/validate_save"]
    old = Path("game/tests/fixtures/balcony-0.1.17.json").read_bytes()
    result = subprocess.run(command, input=old, check=True, stdout=subprocess.PIPE)
    save = json.loads(result.stdout)["state"]
    require((save["room"], save["status"], save["active"], save["buddy"], save["nugs"])
            == (5, "playing", 1, True, 799), "The image did not restore Iulia and Buddy in Clockwork")
    require(subprocess.run(command, input=b"{}").returncode == 2, "Invalid save accepted")
    print("Docker validator opened Clockwork from a Balcony victory and rejected an empty save.")


@contextmanager
def host(live, private):
    # The test server never installs over a running host's validator.
    checker = Path(private) / "validate_save"
    if not checker.exists():
        shutil.copy2(DATA / "sim/debug/examples/validate_save", checker)
    # Reserve an unused loopback port before starting Uvicorn.
    env = dict(os.environ, FLATSPELL_LIVE=str(live), PYTHONPATH="game/tools:game/server",
               PYTHONDONTWRITEBYTECODE="1", FLATSPELL_PRIVATE=str(private),
               FLATSPELL_VALIDATOR=str(checker))
    with socket() as listener:
        listener.bind((HOST, 0))
        fd = listener.fileno()
        command = [sys.executable, "-m", "uvicorn", "flatspell_site:app", "--fd", str(fd),
                   "--no-access-log", "--no-proxy-headers"]
        proc = subprocess.Popen(command, env=env, pass_fds=(fd,))
        try:
            port = listener.getsockname()[1]
            until = monotonic() + 30
            while proc.poll() is None and monotonic() < until:
                test = HTTPConnection(HOST, port, timeout=1)
                try:
                    test.request("GET", "/api/health")
                    if test.getresponse().status == 200:
                        break
                except OSError:
                    pass
                finally:
                    test.close()
                sleep(0.1)
            else:
                raise RuntimeError("Service did not become healthy")
            yield port
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


@contextmanager
def container(live, private):
    name = "flatspell-test-" + uuid4().hex[:12]
    env = dict(os.environ, FLATSPELL_LIVE=str(live), FLATSPELL_PORT="0", FLATSPELL_IMAGE="test",
               FLATSPELL_PRIVATE=str(private),
               FLATSPELL_UID=os.environ.get('FLATSPELL_UID', str(os.getuid())),
               FLATSPELL_GID=os.environ.get('FLATSPELL_GID', str(os.getgid())),
               FLATSPELL_SUBNET=os.environ.get("FLATSPELL_TEST_SUBNET", "10.253.253.16/28"))
    prefix = ["docker", "compose", "--project-name", name, "-f", "game/server/compose.yml"]

    def compose(*args, capture=False):
        return subprocess.run(prefix + list(args), env=env, check=True,
                              stdout=subprocess.PIPE if capture else None, text=True).stdout

    try:
        compose("up", "--detach", "--build", "--wait")
        address = compose("port", "site", "8040", capture=True).strip()
        require(address.startswith(HOST + ":"), "Docker port is not on loopback")
        yield int(address.split(":")[1])
    finally:
        compose("down")


def probe(port, release):
    conn = HTTPConnection(HOST, port, timeout=20)

    def request(path, status=200, method="GET", **headers):
        conn.request(method, path, headers=headers)
        res = conn.getresponse()
        body = res.read()
        require(res.status == status, f"{method} {path} returned HTTP {res.status}")
        if status == 200:
            require(res.getheader("Cache-Control") == "no-store", "Stale content possible")
        return res, body

    try:
        info = json.loads(request("/api/health")[1])
        require(info["storage"] and info["commit"] == release["commit"] and info["art_files"] == len(release["art"]),
                "Unexpected release on loopback")
        for group, prefix in [("web", "/"), ("art", "/art/")]:
            files = release[group]
            for name, checksum in files.items():
                res, body = request(prefix + name)
                kind = TYPES[name] if group == "web" else artbook.TYPES[Path(name).suffix]
                require(res.getheader("Content-Type") == kind
                        and res.getheader("X-Flatspell-Commit") == release["commit"]
                        and sha256(body).hexdigest() == checksum, f"Unexpected response for {name}")
            body = request(prefix)[1]
            require(sha256(body).hexdigest() == files["index.html"], "Incorrect index")
            head, empty = request(prefix, 200, "HEAD")
            require(not empty and int(head.getheader("Content-Length")) == len(body), "Invalid HEAD")
            print(f"Verified {len(files)} {group} files on {prefix}", flush=True)
        for method in ("GET", "HEAD"):
            require(request("/art", 307, method)[0].getheader("Location") == "/art/", "Missing trailing slash")
        head, body = request("/flatspell_bg.wasm", 200, "HEAD")
        require(not body and head.getheader("Content-Type") == "application/wasm", "Invalid Wasm HEAD")
        for path in ("/logs/", "/current.json", "/data/", "/.git/HEAD", "/art/save.json",
                     "/art/%2e%2e/current.json", "/art/extra.png", "/api/docs", "/docs", "/openapi.json"):
            request(path, 404)
        request("/", 405, "POST")
        request("/", 400, Host="example.invalid")
    finally:
        conn.close()


def test(start):
    test_slots.check_storage()
    initial = test_slots.storage.SEED.read_bytes()
    with TemporaryDirectory(dir=DATA) as tmp, TemporaryDirectory(dir=DATA) as private:
        live = Path(tmp)
        release = {"version": json.loads(Path("game/releases.json").read_text())[-1]["version"],
                   "commit": git("rev-parse", "HEAD"), "web": web_files(DATA / "site"),
                   "art": artbook.inventory(DATA / "art")}
        folder = version_dir(live, release)
        folder.mkdir()
        for name in TYPES:
            shutil.copyfile(DATA / "site" / name, folder / name)
        artbook.stage(DATA / "art", folder / "art", release["art"])
        (folder / "art/extra.png").write_bytes(b"unpublished")
        write_atomic(live / "current.json", release)
        with start(live, private) as port:
            probe(port, release)
            env = dict(os.environ, FLATSPELL_TEST_ORIGIN=f"http://{HOST}:{port}",
                       FLATSPELL_TEST_COMMIT=release["commit"])
            subprocess.run(["node", "game/art/test-gallery.mjs"], env=env, check=True)
            subprocess.run(["make", "smoke-web"], env=env, check=True)
            before = test_slots.probe_slot(port, Path("logs/from-native.json").read_bytes(),
                                           Path("logs/from-browser.json").read_bytes())
        test_slots.interrupt_writer(private)
        with start(live, private) as port:
            test_slots.verify_restart(port, before)
        test_slots.check_recovery(start, live, private, before)
        with start(live, private) as port:
            env.update(FLATSPELL_TEST_ORIGIN=f"http://{HOST}:{port}")
            subprocess.run(["node", "game/art/test-slot.mjs"], env=env, check=True)
            require(initial == test_slots.storage.SEED.read_bytes(), "Changed the committed starter")
            # Test tamper rejection and a release switch without restarting the server.
            index = folder / "art/index.html"
            original = index.read_bytes()
            index.write_bytes(b"changed")
            conn = HTTPConnection(HOST, port, timeout=5)
            try:
                conn.request("GET", "/art/")
                require(conn.getresponse().status == 503, "Modified file was served")
                conn.close()
                conn.request("GET", "/api/health")
                require(conn.getresponse().status == 503, "Damaged book passed readiness checks")
                conn.close()
                index.write_bytes(original)
                changed = {**release, "commit": "0" * 40}
                staged = live / "staged"
                shutil.copytree(folder, staged)
                for page in [staged / "index.html", staged / "art/index.html"]:
                    page.write_bytes(page.read_bytes() + b"<!-- new release -->")
                changed["web"] = web_files(staged)
                changed["art"] = artbook.inventory(staged / "art")
                new = version_dir(live, changed)
                staged.rename(new)
                # Swap the pointer while both complete releases are still readable.
                write_atomic(live / "current.json", changed)
                probe(port, changed)
                write_atomic(live / "current.json", {**changed, "version": "999.0.0"})
                test_slots.degraded(port)
                write_atomic(live / "current.json", changed)
                require(current(live)[1] == new and index.read_bytes() == original,
                        "Server missed release switch or changed the previous book")
                write_atomic(live / "current.json", release)
                probe(port, release)
                for capture, label in [("web-title", "title"), ("gallery", "book")]:
                    shutil.copyfile(f"logs/{capture}.png", f"logs/service-{label}.png")
                print("Rejected unpublished and modified files. Game and art book switched and rolled back together.", flush=True)
            finally:
                conn.close()
        # A private copy with a newer schema must be preserved, even during startup.
        unknown = Path(private) / "flatspell.sqlite3"
        with test_slots.storage.database(unknown) as db, db:
            db.execute("PRAGMA user_version=99")
        snapshot = unknown.read_bytes()
        with start(live, private) as port:
            test_slots.degraded(port)
        require(unknown.read_bytes() == snapshot, "Modified the unsupported database")


if __name__ == "__main__":
    if sys.argv[1] == "validator":
        validator_image()
    elif sys.argv[1] == "probe":
        probe(PORT, current(DATA / "live")[0])
    else:
        test({"host": host, "container": container}[sys.argv[1]])
