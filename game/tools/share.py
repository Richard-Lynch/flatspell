"""Temporary public link to exactly the installed Flatspell game files."""
from contextlib import contextmanager
import fcntl
from hashlib import sha256
from http.client import HTTPSConnection
from http.server import ThreadingHTTPServer
import os
from pathlib import Path
import platform
import re
import signal
import subprocess
import sys
import tarfile
import tempfile
from threading import BoundedSemaphore, Event, Thread
from time import monotonic

from deploy import DATA, HOST, TYPES, Handler, current, digest, git, regular, require, web_files

# Use the primary installation even from a linked topic checkout.
HOME = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")).parent / "data"
LIVE = HOME / "live"
STATE = HOME / "edge"
URL = STATE / "url"
STOP = STATE / "stop"
DOMAIN = re.compile(r"https://[a-z0-9][a-z0-9-]{0,62}\.trycloudflare\.com")
PUBLIC = frozenset(("index.html", "flatspell.js", "flatspell_bg.wasm", "OFL.txt"))
VERSION = "2026.12.0"
DIGESTS = {
    "darwin-arm64.tgz": "898c3fbb9660b56c1badc03e9cb978e9c503c206dc9ce611126da681de726d60",
    "darwin-amd64.tgz": "09d1bf18ac1659e14d008e4111be2e312b0227173ace39f96219c8e1fa3bf5a7",
    "linux-amd64": "55a73f40dfac9bee4a3bde83d8e8ff9364ba35816c4921adca949dc4fb9ba3ef",
    "linux-arm64": "113022beb797eb4bb1fa4a32f451aac7ea013dbfad1a55ee22b59c424bf2d373",
}


def asset_name(system, machine):
    arch = {"aarch64": "arm64", "x86_64": "amd64"}.get(machine, machine)
    asset = f"{system.lower()}-{arch}" + (".tgz" if system == "Darwin" else "")
    require(asset in DIGESTS, "Expected macOS or Linux on Apple Silicon, ARM64 or x86-64")
    return asset


@contextmanager
def child(command, **options):
    """Always reap the owned child, even on startup failure or cancellation."""
    process = subprocess.Popen(command, stdin=subprocess.DEVNULL, **options)
    try:
        yield process
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


def setup(cancelled=lambda: False):
    asset = asset_name(platform.system(), platform.machine())
    name = f"cloudflared-{asset}"
    path = STATE / f"{VERSION}-{name}"
    expected = DIGESTS[asset]
    if not path.exists() or digest(path) != expected:
        source = f"https://github.com/cloudflare/cloudflared/releases/download/{VERSION}/{name}"
        with tempfile.TemporaryDirectory(dir=STATE) as tmp:
            download = Path(tmp) / name
            command = ["curl", "-q", "-fsSL", "--proto", "=https", "--proto-redir", "=https",
                       "--retry", "2", "--max-time", "120", "-o", download, source]
            with child(command) as process:
                while process.poll() is None:
                    if cancelled():
                        return None
                    Event().wait(0.2)
                require(process.returncode == 0, "Could not download cloudflared")
            require(digest(download) == expected, "Cloudflare download checksum mismatch")
            os.replace(download, path)
    print(f"Verified cloudflared {VERSION} for {asset}.")
    return path


def executable(path, folder):
    binary = folder / "cloudflared"
    if path.suffix == ".tgz":
        with tarfile.open(path, "r:gz") as archive:
            member = archive.getmember("cloudflared")
            require(member.isfile() and 0 < member.size < 100_000_000, "Bad cloudflared archive")
            with archive.extractfile(member) as source:
                binary.write_bytes(source.read())
    else:
        binary.write_bytes(path.read_bytes())
    binary.chmod(0o700)
    return binary


class PublicGame(Handler):
    """No proxying to local ports, API, logs, app bundles, saves or art sources."""

    server_version = "Flatspell"
    sys_version = ""
    timeout = 15

    # The Wasm is large. Bound concurrent buffers even on slow links.
    streams = BoundedSemaphore(4)

    def do_GET(self):
        path = self.path.partition("?")[0]
        if path != "/" and (not path.startswith("/") or path[1:] not in PUBLIC):
            self.send_error(404)
            return
        if not self.streams.acquire(blocking=False):
            self.send_error(503)
            return
        try:
            super().do_GET()
        except (BrokenPipeError, ConnectionResetError, TimeoutError):
            pass
        finally:
            self.streams.release()

    do_HEAD = do_GET

    def log_message(self, *args):
        pass

    def end_headers(self):
        self.send_header("X-Robots-Tag", "noindex, nofollow, noarchive")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Security-Policy", "frame-ancestors 'none'")
        super().end_headers()


def checked_url():
    link = regular(URL).read_text().strip()
    require(DOMAIN.fullmatch(link), "No valid Quick Tunnel URL")
    return link


def lock_available(handle):
    try:
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return True
    except BlockingIOError:
        return False


@contextmanager
def instance():
    with (STATE / "lock").open("a") as handle:
        require(lock_available(handle), "Already sharing. Use make share-status")
        URL.unlink(missing_ok=True)
        STOP.unlink(missing_ok=True)
        try:
            yield
        finally:
            URL.unlink(missing_ok=True)
            STOP.unlink(missing_ok=True)


def running():
    with (STATE / "lock").open("a") as handle:
        return not lock_available(handle)


def status():
    require(running(), "No live share. Start one with make share")
    require(URL.is_file(), "The share is starting")
    print(checked_url(), flush=True)


def stop():
    if running():
        STOP.touch()
        for _ in range(100):
            if not running():
                break
            Event().wait(0.1)
        require(not running(), "Stop still in progress. Check the terminal running make share")
    print("Sharing stopped.")


def announce(output):
    for line in output:
        # Quick Tunnel prints the assigned URL inside a box. Startup logs
        # also mention api.trycloudflare.com, including on failed requests.
        link = next((s for s in line.split()
                     if DOMAIN.fullmatch(s) and s != "https://api.trycloudflare.com"), None)
        if link and not URL.exists():
            candidate = STATE / "next"
            candidate.write_text(link + "\n")
            os.replace(candidate, URL)
            print("Quick Tunnel assigned. Check availability with make share-probe.", flush=True)
            print(link, flush=True)
        elif " ERR " in line or "error" in line.lower():
            print(line.rstrip(), file=sys.stderr, flush=True)


def connect(binary, origin, closed):
    """Keep the tunnel alive until the owner, terminal or stop marker closes it."""
    env = {"HOME": str(binary.parent), "PATH": "/usr/bin:/bin", "TUNNEL_TRANSPORT_PROTOCOL": "http2"}
    command = [binary, "tunnel", "--no-autoupdate", "--metrics", f"{HOST}:0", "--url", origin]
    if closed.is_set() or STOP.exists():
        return
    reader = None
    try:
        with child(command, cwd=binary.parent, env=env, stdout=subprocess.PIPE,
                   stderr=subprocess.STDOUT, text=True, errors="replace") as process:
            reader = Thread(target=announce, args=(process.stdout,), daemon=True)
            reader.start()
            deadline = monotonic() + 90
            while not closed.wait(0.25) and not STOP.exists():
                require(process.poll() is None, "cloudflared exited. Check its output and retry")
                require(URL.exists() or monotonic() < deadline, "No Quick Tunnel hostname assigned")
    finally:
        if reader is not None and reader.ident is not None:
            reader.join()


def share():
    require(DATA == HOME, "Start sharing in the primary checkout")
    require(PUBLIC == TYPES.keys(), "Review the game file list before sharing")
    info, folder = current(LIVE)
    require(web_files(folder) == info["web"], "Install a verified browser release first")
    # Only a release installed from main may seed a public session. From now
    # on, serve that immutable copy until the installer swaps current.json.
    commit = info["commit"]
    require(git("merge-base", commit, "origin/main") == commit
            and git("rev-parse", commit + "^{tree}") == info["tree"],
            "The installed build is not a verified main revision")
    closed = Event()
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda *_: closed.set())

    def cancelled():
        return closed.is_set() or STOP.exists()

    with instance(), tempfile.TemporaryDirectory(dir=STATE) as tmp:
        archive = setup(cancelled)
        if cancelled() or archive is None:
            return
        binary = executable(archive, Path(tmp))
        # This independent origin stays up across app and local server restarts.
        with ThreadingHTTPServer((HOST, 0), PublicGame) as server:
            server.live = LIVE
            origin = f"http://{HOST}:{server.server_port}"
            print(f"Sharing game {info['commit']} only. Stop with Ctrl+C or make share-stop.", flush=True)
            Thread(target=server.serve_forever, daemon=True).start()
            try:
                connect(binary, origin, closed)
            finally:
                server.shutdown()


def probe():
    require(running(), "No active Quick Tunnel")
    host = checked_url().removeprefix("https://")
    info, folder = current(LIVE)
    require(info["web"] == web_files(folder), "Damaged local game")
    for name, kind in TYPES.items():
        client = HTTPSConnection(host, timeout=90)
        try:
            client.request("GET", "/" if name == "index.html" else "/" + name,
                           headers={"Accept-Encoding": "identity"})
            response = client.getresponse()
            require(response.status == 200, f"{name} returned HTTP {response.status}")
            require(response.getheader("Content-Type") == kind
                    and "no-store" in response.getheader("Cache-Control", "")
                    and response.getheader("X-Flatspell-Commit") == info["commit"],
                    f"Check {name} headers. Wait for DNS and retry after deployment")
            expected = (folder / name).stat().st_size
            require(sha256(response.read(expected + 1)).hexdigest() == info["web"][name],
                    f"Unexpected {name} response")
            print(f"{name} verified ({kind})", flush=True)
        finally:
            client.close()
    for path in ("/art/", "/api/health", "/api/save", "/api/save/backup", "/starter.sqlite3",
                 "/data/private/flatspell.sqlite3", "/data/", "/save.json", "/.git/HEAD"):
        client = HTTPSConnection(host, timeout=15)
        try:
            client.request("GET", path)
            require(client.getresponse().status in (403, 404), f"Unexpected response for {path}")
        finally:
            client.close()
    require(current(LIVE)[0] == info, "Local release changed. Probe again")
    print("Verified the public game and rejected private paths for", info["commit"])


def main():
    os.umask(0o077)
    STATE.mkdir(mode=0o700, exist_ok=True)
    require(STATE.resolve() == STATE, "Refusing linked share directory")
    {"setup": setup, "run": share, "status": status, "stop": stop, "probe": probe}[sys.argv[1]]()


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"Share unavailable: {error}")
