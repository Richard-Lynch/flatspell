"""Install a tested main tree and serve its immutable local Web build."""
from contextlib import contextmanager
from hashlib import file_digest, sha256
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile

import artbook


ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data"
MAC = sys.platform == "darwin"
HOST, PORT = "127.0.0.1", 8040
IDENTIFIER = "io.github.richard-lynch.flatspell"
TYPES = {
    "index.html": "text/html; charset=utf-8",
    "flatspell.js": "text/javascript; charset=utf-8",
    "flatspell_bg.wasm": "application/wasm",
    "OFL.txt": "text/plain; charset=utf-8",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def revision():
    commit = git("rev-parse", "HEAD")
    require(git("branch", "--show-current") == "main", "Only main can be deployed")
    require(not git("status", "--porcelain"), "Commit or move local changes before deployment")
    require(commit == git("rev-parse", "refs/remotes/origin/main"), "Run make sync first")
    return commit


def regular(path):
    require(not path.is_symlink() and path.is_file() and path.stat().st_size, f"Invalid file {path}")
    return path


def directory(path):
    require(not path.is_symlink() and path.is_dir(), f"Expected a real directory at {path}")
    return path


def digest(path):
    with regular(path).open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def web_files(folder):
    files = {name: digest(directory(folder) / name) for name in TYPES}
    with (folder / "flatspell_bg.wasm").open("rb") as wasm:
        require(wasm.read(8) == b"\0asm\x01\0\0\0", "Invalid Wasm header")
    return files


def signature(app):
    subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)


def native_files(app, mac, verify=signature):
    directory(app)
    files = {}
    for file in sorted(app.rglob("*")):
        require(not file.is_symlink(), f"Unexpected link {file}")
        if not file.is_dir():
            files[str(file.relative_to(app))] = digest(file)
    exe = app / ("Contents/MacOS/Flatspell" if mac else "flatspell")
    require(os.access(regular(exe), os.X_OK), f"Not executable {exe}")
    regular(app / ("Contents/Resources/OFL.txt" if mac else "OFL.txt"))
    if mac:
        plist = plistlib.loads(regular(app / "Contents/Info.plist").read_bytes())
        require(isinstance(plist, dict) and plist.get("CFBundleIdentifier") == IDENTIFIER
                and plist.get("CFBundleExecutable") == "Flatspell"
                and plist.get("CFBundlePackageType") == "APPL", f"Unrecognised app at {app}")
        verify(app)
    return files


def bundle(data, mac):
    return data / "dist" / ("Flatspell.app" if mac else "Flatspell")


def record_test(kind):
    # A squash merge changes the commit ID but can preserve every source byte.
    require(kind in {"native", "web"}, "Unknown release test")
    receipt = DATA / f"tested-{kind}.json"
    if git("status", "--porcelain"):
        print("Working tree has changes. Skipping release receipt.")
        return
    files = native_files(bundle(DATA, MAC), MAC) if kind == "native" else web_files(DATA / "site")
    write_atomic(receipt, {"tree": git("rev-parse", "HEAD^{tree}"), "files": files})
    print(f"Recorded {kind} test in {receipt}")


def write_atomic(path, value):
    with tempfile.TemporaryDirectory(dir=path.parent) as scratch:
        new = Path(scratch) / "new.json"
        new.write_text(json.dumps(value, sort_keys=True) + "\n")
        os.replace(new, path)


def candidate(data, mac, commit, tree, verify=signature):
    release = {"commit": commit, "tree": tree}
    for kind in ("native", "web"):
        receipt = json.loads(regular(data / f"tested-{kind}.json").read_text())
        files = native_files(bundle(data, mac), mac, verify) if kind == "native" else web_files(data / "site")
        require(receipt == {"tree": tree, "files": files}, f"{kind} changed since testing. Run make deploy")
        release[kind] = files
    return release


@contextmanager
def installed(app, applications, expected, verify=signature):
    """Keep the old app available until both client checks and the Web switch succeed."""
    applications.mkdir(exist_ok=True)
    target = directory(applications) / "Flatspell.app"
    scratch = Path(tempfile.mkdtemp(dir=applications, prefix=".flatspell-"))
    incoming = scratch / target.name
    old = scratch / "previous.app"
    committed = False
    try:
        shutil.copytree(app, incoming, symlinks=True)
        require(native_files(incoming, True, verify) == expected, "Copy differs from tested app")
        if target.is_symlink() or target.exists():
            native_files(target, True, verify)
            target.rename(old)
        try:
            incoming.rename(target)
            try:
                require(native_files(target, True, verify) == expected, "Installed app differs")
                yield
                committed = True
            except BaseException:
                target.rename(incoming)
                raise
        except BaseException:
            if old.exists():
                old.rename(target)
            raise
    finally:
        # If restoration itself fails, leave the old bundle intact in scratch.
        if committed or not old.exists():
            shutil.rmtree(scratch, ignore_errors=True)


def version_dir(live, release):
    commit = release["commit"]
    require(re.fullmatch("[a-f0-9]{40}", commit), "Invalid deployment commit")
    fingerprint = sha256(json.dumps(release["web"], sort_keys=True).encode()).hexdigest()
    return directory(live) / f"{commit}-{fingerprint[:16]}"


def activate(data, applications, mac, release, verify=signature):
    live = data / "live"
    live.mkdir(exist_ok=True)
    folder = version_dir(live, release)
    pointer = live / "current.json"
    previous = current(live) if pointer.is_symlink() or pointer.exists() else None
    if not folder.exists():
        with tempfile.TemporaryDirectory(dir=live) as scratch:
            staging = Path(scratch) / "site"
            staging.mkdir()
            for name in TYPES:
                shutil.copyfile(regular(data / "site" / name), staging / name)
            require(web_files(staging) == release["web"], "Web build changed while copying")
            staging.rename(folder)
    require(web_files(folder) == release["web"], "Damaged Web deployment")
    if "art" in release:
        artbook.publish(data / "art", folder, release, previous)
    from bundle import verify_icon, web_archive
    icon = bundle(data, mac) / "Contents/Resources/Star.icns" if mac else None
    if "art" in release:
        book = artbook.path_for(folder, release)
        verify_icon(artbook.regular(book, "index.html").read_bytes(), icon)
    archive = data / "dist/Flatspell-web.zip"
    with web_archive(folder, archive, release["web"], icon):
        if mac:
            with installed(bundle(data, True), applications, release["native"], verify):
                write_atomic(pointer, release)
        else:
            # The Linux package is already in its final location.
            require(native_files(bundle(data, False), False) == release["native"], "Invalid Linux package")
            write_atomic(pointer, release)


def current(live):
    info = json.loads(regular(directory(live) / "current.json").read_text())
    return info, directory(version_dir(live, info))


class Handler(BaseHTTPRequestHandler):
    """Select one release per request. Never use the request path as a filesystem path."""

    def do_GET(self):
        path = self.path.partition("?")[0]
        name = "index.html" if path == "/" else path.removeprefix("/")
        if name not in TYPES or not path.startswith("/"):
            self.send_error(404)
            return
        try:
            info, folder = current(self.server.live)
            body = regular(folder / name).read_bytes()
            require(sha256(body).hexdigest() == info["web"][name], "File changed")
        except (ValueError, KeyError, OSError, TypeError):
            self.send_error(503)
            return
        self.send_response(200)
        self.send_header("Content-Type", TYPES[name])
        self.send_header("Content-Length", str(len(body)))
        self.send_header("X-Flatspell-Commit", info["commit"])
        self.end_headers()
        if self.command == "GET":
            self.wfile.write(body)

    do_HEAD = do_GET

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()


def serve():
    live = DATA / "live"
    info, folder = current(live)
    require(web_files(folder) == info["web"], "Damaged Web deployment")
    with ThreadingHTTPServer((HOST, PORT), Handler) as server:
        server.live = live
        print(f"Flatspell {info['commit']} at http://{HOST}:{PORT}/", flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


def probe(release):
    info, folder = current(DATA / "live")
    if "art_folder" in info:
        release["art_folder"] = info["art_folder"]
    require(artbook.inventory(artbook.path_for(folder, info)) == release["art"],
            "Installed art differs from the generated book")
    require(info == release, "Live release differs from the tested candidate")
    if MAC:
        app = Path.home() / "Applications/Flatspell.app"
        require(native_files(app, True) == release["native"], "Installed app differs from candidate")
    for name, kind in TYPES.items():
        client = HTTPConnection(HOST, PORT, timeout=15)
        try:
            client.request("GET", "/" if name == "index.html" else "/" + name)
            response = client.getresponse()
            require(response.status == 200 and response.getheader("Content-Type") == kind
                    and response.getheader("Cache-Control") == "no-store"
                    and response.getheader("X-Flatspell-Commit") == release["commit"]
                    and sha256(response.read()).hexdigest() == release["web"][name],
                    f"Unexpected live response for {name}")
            print(f"{name} verified ({kind})")
        finally:
            client.close()


def main(args):
    task = args[0]
    if task == "test":
        return test()
    if task == "tested":
        return record_test(args[1])
    if task == "serve":
        return serve()
    commit = revision()
    if task == "revision":
        return print(commit)
    require(sys.platform in {"darwin", "linux"}, "Expected macOS or Linux")
    require(len(args) == 1 or args[1] == commit, "Main changed during verification")
    release = candidate(DATA, MAC, commit, git("rev-parse", "HEAD^{tree}"))
    release["version"] = json.loads((ROOT / "game/releases.json").read_text())[-1]["version"]
    release["art"] = artbook.inventory(DATA / "art")
    require(regular(DATA / "art/atlas.json").read_bytes() == regular(ROOT / "game/assets/atlas.json").read_bytes(),
            "Stale atlas. Run make art")
    if task == "deploy":
        require(not MAC or os.geteuid() != 0, "Run deployment as your login user")
        activate(DATA, Path.home() / "Applications", MAC, release)
        print(f"Deployed {commit} to {DATA / 'live'}")
        print(Path.home() / "Applications/Flatspell.app" if MAC else bundle(DATA, False))
    elif task == "probe":
        probe(release)
        print(f"Verified installed and running release {commit}")
    else:
        raise ValueError(task)


def test():
    """Exercise both packaging formats on either host, without binding a port."""
    import socket
    from types import SimpleNamespace
    from unittest import TestCase
    from unittest.mock import patch

    check = TestCase()
    tree = "a" * 40
    first, second = "1" * 40, "2" * 40
    for branch, changes, remote in (("topic", "", first), ("main", "dirty", first), ("main", "", second)):
        with patch(__name__ + ".git", side_effect=[first, branch, changes, remote]), check.assertRaises(ValueError):
            revision()

    def request(path, expected=200, method="GET", commit=first):
        # Wire a real HTTP request and response together with an in-process socket pair.
        left, right = socket.socketpair()
        with left, right, patch.object(Handler, "log_message"):
            client = HTTPConnection(HOST)
            client.sock = left
            client.request(method, path)
            Handler(right, (HOST, 0), SimpleNamespace(live=live))
            response = client.getresponse()
            check.assertEqual(response.status, expected, path)
            check.assertEqual(response.getheader("Cache-Control"), "no-store")
            body = response.read()
            if expected == 200:
                name = path[1:] or "index.html"
                check.assertEqual(response.getheader("Content-Type"), TYPES[name])
                check.assertEqual(response.getheader("X-Flatspell-Commit"), commit)
                check.assertEqual(body, b"" if method == "HEAD" else (site / name).read_bytes())

    for mac in (True, False):
        with tempfile.TemporaryDirectory(dir=DATA) as scratch:
            data = Path(scratch)
            live, site, apps = data / "live", data / "site", data / "Applications"
            app = bundle(data, mac)
            target = apps / "Flatspell.app"
            exe = app / ("Contents/MacOS/Flatspell" if mac else "flatspell")
            exe.parent.mkdir(parents=True)
            exe.write_bytes(b"fixture one")
            exe.chmod(0o755)
            resources = app / "Contents/Resources" if mac else app
            resources.mkdir(exist_ok=True)
            (resources / "OFL.txt").write_text("fixture")
            if mac:
                plist = dict(CFBundleIdentifier=IDENTIFIER, CFBundleExecutable="Flatspell", CFBundlePackageType="APPL")
                (app / "Contents/Info.plist").write_bytes(plistlib.dumps(plist))
                (resources / "Star.icns").write_bytes(b"icns\x00\x00\x00\x13icp5\x00\x00\x00\x0bpng")
            site.mkdir()
            for name in TYPES:
                (site / name).write_bytes(b"\0asm\x01\0\0\0" if name.endswith(".wasm") else name.encode())
            from bundle import verify_icon
            tab = b'<link rel="icon" href="data:image/png;base64,cG5n">'
            study = b'<img src="data:image/png;base64,cG5n">'
            icon = resources / "Star.icns" if mac else None
            verify_icon(tab + study + study, icon)
            for broken in (study, tab + tab, tab + b'<link rel="icon">'):
                with check.assertRaises(ValueError):
                    verify_icon(broken, icon)
            if mac:
                # A study matching the real star cannot hide a different tab icon.
                with check.assertRaises(ValueError):
                    verify_icon(tab.replace(b"cG5n", b"YWJj") + study, icon)
            (site / "index.html").write_bytes(tab)
            (site / "extra.txt").write_text("private")
            signatures = []
            verify = signatures.append  # The fixtures are inert text, never launched or signed.
            for kind, files in (("native", native_files(app, mac, verify)), ("web", web_files(site))):
                write_atomic(data / f"tested-{kind}.json", {"tree": tree, "files": files})
            with check.assertRaises(ValueError):
                candidate(data, mac, first, "other-tree", verify)
            release = candidate(data, mac, first, tree, verify)
            activate(data, apps, mac, release, verify)
            info, folder = current(live)
            archive = data / "dist/Flatspell-web.zip"
            first_zip = archive.read_bytes()
            check.assertEqual(info, release)
            check.assertEqual({item.name for item in folder.iterdir()}, set(TYPES))
            if mac:
                check.assertIn(target, signatures)
                moved = apps / "protected.app"
                target.rename(moved)
                target.symlink_to(moved)
                with check.assertRaises(ValueError):
                    activate(data, apps, mac, release, verify)
                check.assertTrue(target.is_symlink())
                target.unlink()
                moved.rename(target)
                other = target / "Contents/Info.plist"
                other.write_bytes(plistlib.dumps({**plist, "CFBundleIdentifier": "other"}))
                with check.assertRaises(ValueError):
                    activate(data, apps, mac, release, verify)
                check.assertEqual(plistlib.loads(other.read_bytes())["CFBundleIdentifier"], "other")
                other.write_bytes(plistlib.dumps(plist))
            else:
                check.assertFalse(apps.exists())
            for name in TYPES:
                request("/" + name)
            request("/")
            request("/flatspell_bg.wasm", method="HEAD")
            (folder / "extra.txt").write_text("private")
            for path in ["/extra.txt", "/current.json", "/../current.json", "/site/", "/%2e%2e/OFL.txt"]:
                request(path, 404)
            (folder / "OFL.txt").unlink()
            (folder / "OFL.txt").symlink_to(site / "OFL.txt")
            request("/OFL.txt", 503)
            (folder / "OFL.txt").unlink()
            shutil.copyfile(site / "OFL.txt", folder / "OFL.txt")
            (site / "flatspell_bg.wasm").write_bytes(b"bad")
            with check.assertRaises(ValueError):
                web_files(site)
            (site / "flatspell_bg.wasm").write_bytes(b"\0asm\x01\0\0\0new")
            with check.assertRaises(ValueError):
                candidate(data, mac, first, tree, verify)
            exe.write_bytes(b"fixture two")
            updated = dict(release, commit=second, native=native_files(app, mac, verify), web=web_files(site))
            # A broken art export must leave the complete previous release active.
            drawings = data / "art"
            drawings.mkdir()
            meta = '{"sheets":[],"panels":[["sample"]]}'
            (drawings / "index.html").write_bytes(tab + study + f"<script>{meta}</script>".encode())
            (drawings / "atlas.json").write_text(meta)
            (drawings / "sample.png").write_bytes(b"test frame")
            (drawings / "sample.svg").write_bytes(b"<svg/>")
            (drawings / "notes.txt").write_text("not published")
            updated["art"] = artbook.inventory(drawings)
            (drawings / "sample.svg").write_text("edited")
            with check.assertRaises(ValueError):
                activate(data, apps, mac, updated, verify)
            check.assertEqual(current(live), (release, folder))
            check.assertEqual(archive.read_bytes(), first_zip)
            (drawings / "sample.svg").unlink()
            (drawings / "sample.svg").symlink_to(drawings / "sample.png")
            with check.assertRaises(ValueError):
                artbook.inventory(drawings)
            (drawings / "sample.svg").unlink()
            (drawings / "sample.svg").write_bytes(b"<svg/>")
            with patch(__name__ + ".write_atomic", side_effect=OSError), check.assertRaises(OSError):
                activate(data, apps, mac, updated, verify)
            check.assertEqual(current(live), (release, folder))
            check.assertEqual(archive.read_bytes(), first_zip)
            if mac:
                check.assertEqual(native_files(target, True, verify), release["native"])
            activate(data, apps, mac, updated, verify)
            check.assertEqual(current(live)[0], updated)
            check.assertNotEqual(archive.read_bytes(), first_zip)
            served = current(live)[1] / "art"
            check.assertEqual(artbook.inventory(served), updated["art"])
            check.assertFalse((served / "notes.txt").exists())
            request("/art/index.html", 404)
            # The WebAssembly listener must find the same game after an
            # art-only refresh, a failed publication or a repair.
            before = current(live)
            (drawings / "sample.png").write_bytes(b"revised frame")
            fresh = dict(updated, art=artbook.inventory(drawings))
            with patch(__name__ + ".write_atomic", side_effect=OSError), check.assertRaises(OSError):
                activate(data, apps, mac, fresh, verify)
            check.assertEqual(current(live), before)
            check.assertEqual(artbook.inventory(served), updated["art"])
            activate(data, apps, mac, fresh, verify)
            info, same = current(live)
            check.assertEqual(same, before[1])
            refreshed = artbook.path_for(same, info)
            check.assertNotEqual(refreshed, served)
            check.assertEqual(artbook.inventory(refreshed), fresh["art"])
            (refreshed / "sample.png").write_bytes(b"damaged")
            activate(data, apps, mac, fresh, verify)
            info, same = current(live)
            repaired = artbook.path_for(same, info)
            check.assertNotEqual(refreshed, repaired)
            check.assertEqual(artbook.inventory(repaired), fresh["art"])
            activate(data, apps, mac, fresh, verify)
            check.assertEqual(artbook.path_for(same, current(live)[0]), repaired)
            with check.assertRaises(ValueError):
                artbook.path_for(same, {"art_folder": "../private"})
            request("/flatspell_bg.wasm", commit=second)
            if mac:
                check.assertEqual(native_files(target, True, verify), updated["native"])
    print("Passed macOS and Linux release guards, rollback and HTTP checks.")


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (ValueError, OSError, KeyError, plistlib.InvalidFileException, subprocess.CalledProcessError) as error:
        sys.exit(f"Flatspell deployment failed: {error}")
