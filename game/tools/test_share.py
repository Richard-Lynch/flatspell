"""Exercise Quick Tunnel lifecycle and public responses without an internet connection."""
from http.client import HTTPConnection
from pathlib import Path
from socket import socketpair
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest import TestCase, main
from unittest.mock import patch

from deploy import DATA, TYPES, version_dir, web_files, write_atomic
import deploy
import share


class ShareTests(TestCase):
    def setUp(self):
        tmp = TemporaryDirectory(dir=DATA)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.live = self.root
        context = patch.multiple(share, STATE=self.root, URL=self.root / "url", STOP=self.root / "stop")
        context.start()
        self.addCleanup(context.stop)

    def test_only_one_share_and_no_stale_public_url(self):
        self.assertFalse(share.running())
        with share.instance():
            self.assertTrue(share.running())
            with self.assertRaises(ValueError), share.instance():
                self.fail("A second start should not replace the link")
            link = "https://example-unit-test.trycloudflare.com"
            with patch("builtins.print"):
                share.announce(["Starting https://api.trycloudflare.com",
                                link + "/error", link + ".invalid", "not" + link])
                self.assertFalse(share.URL.exists())
                share.announce([f"| {link} |"])
            self.assertEqual(share.checked_url(), link)
            for invalid in (link + ".invalid", link + "/anything", "http://127.0.0.1"):
                share.URL.write_text(invalid)
                with self.assertRaises(ValueError):
                    share.checked_url()
        self.assertFalse(share.running())
        self.assertFalse(share.URL.exists())

    def test_stop_before_launch_or_while_downloading(self):
        with patch("share.subprocess.Popen") as start:
            share.STOP.touch()
            share.connect(self.root / "tool", "http://127.0.0.1:1", share.Event())
            start.assert_not_called()
            start.return_value.poll.return_value = None
            self.assertIsNone(share.setup(lambda: True))
            start.return_value.terminate.assert_called_once()
            start.return_value.wait.assert_called_once()

    def test_child_exit_reaps_reader_and_removes_url(self):
        with patch("share.subprocess.Popen") as start, patch("builtins.print"):
            process = start.return_value
            process.stdout = ["| https://example-unit-test.trycloudflare.com |"]
            process.poll.return_value = 1
            with self.assertRaisesRegex(ValueError, "exited"), share.instance():
                share.connect(self.root / "tool", "http://127.0.0.1:1", share.Event())
            self.assertFalse(share.running())
            self.assertFalse(share.URL.exists())
            self.assertEqual(start.call_args.kwargs["env"]["HOME"], str(self.root))
            process.terminate.assert_not_called()

    def test_stop_running_process(self):
        with patch("share.subprocess.Popen") as start, patch("builtins.print"):
            process = start.return_value
            process.poll.return_value = None
            process.stdout = []
            stopped = share.Event()
            start.side_effect = lambda *a, **kw: (stopped.set(), process)[1]
            with share.instance():
                share.connect(self.root / "tool", "http://127.0.0.1:1", stopped)
            process.terminate.assert_called_once()
            process.wait.assert_called_once()

    def test_installer_pins_each_platform(self):
        for os_name in ("Darwin", "Linux"):
            for arch in ("arm64", "aarch64", "x86_64"):
                self.assertRegex(share.DIGESTS[share.asset_name(os_name, arch)], "^[a-f0-9]{64}$")
        with self.assertRaises(ValueError):
            share.asset_name("Darwin", "unknown")

    def publish(self, label):
        site = self.root / "build"
        site.mkdir()
        for name in TYPES:
            content = b"\0asm\x01\0\0\0" if name.endswith(".wasm") else b""
            (site / name).write_bytes(content + label.encode())
        info = {"commit": label * 40, "web": web_files(site)}
        target = version_dir(self.root, info)
        site.rename(target)
        write_atomic(self.root / "current.json", info)
        return target

    def get(self, path, status=200, method="GET", commit=None):
        left, right = socketpair()
        with left, right:
            client = HTTPConnection("127.0.0.1")
            client.sock = left
            client.request(method, path)
            share.PublicGame(right, ("127.0.0.1", 0), SimpleNamespace(live=self.live))
            response = client.getresponse()
            self.assertEqual(response.status, status, path)
            self.assertEqual(response.getheader("Cache-Control"), "no-store")
            self.assertIn("noindex", response.getheader("X-Robots-Tag"))
            if commit is not None:
                self.assertEqual(response.getheader("X-Flatspell-Commit"), commit)
            return response.read()

    def test_no_tunnel_launch_from_a_development_worktree(self):
        with patch.object(share, "DATA", self.root / "worktree/data"), patch.object(share, "setup") as start:
            with self.assertRaisesRegex(ValueError, "primary checkout"):
                share.share()
            start.assert_not_called()

    def test_rebuild_and_failed_deploy_cannot_change_public_game(self):
        data = self.root / "primary/data"
        topics = self.root / "topic/data"
        site = data / "site"
        site.mkdir(parents=True)
        app = deploy.bundle(data, False)
        app.mkdir(parents=True)
        (app / "flatspell").write_bytes(b"native package")
        (app / "flatspell").chmod(0o755)
        (app / "OFL.txt").write_bytes(b"licence")

        def build(destination, label):
            destination.mkdir(parents=True, exist_ok=True)
            for name in TYPES:
                prefix = b"\0asm\x01\0\0\0" if name.endswith(".wasm") else b""
                if name == "index.html":
                    prefix = b'<link rel="icon" href="data:image/png;base64,cG5n">'
                (destination / name).write_bytes(prefix + label.encode())

        def candidate(label):
            return {"commit": label * 40, "web": web_files(site),
                    "native": deploy.native_files(app, False)}

        self.live = data / "live"
        build(site, "one")
        initial = candidate("1")
        deploy.activate(data, data / "Applications", False, initial)
        original = {name: self.get("/" + name, commit=initial["commit"]) for name in TYPES}
        # Neither a local preview nor preparing the primary build publishes files.
        build(topics / "site", "unmerged")
        build(site, "two")
        replacement = candidate("2")
        with patch.object(deploy, "write_atomic", side_effect=OSError), self.assertRaises(OSError):
            deploy.activate(data, data / "Applications", False, replacement)
        for name in TYPES:
            self.assertEqual(self.get("/" + name, commit=initial["commit"]), original[name])
        # Only the last step, the atomic switch to the installed revision, updates the origin.
        deploy.activate(data, data / "Applications", False, replacement)
        for name in TYPES:
            body = self.get("/" + name, commit=replacement["commit"])
            self.assertEqual(body, (site / name).read_bytes())
            self.assertNotEqual(body, original[name])

    def test_live_switch_and_allowlist(self):
        for label in ("a", "b"):
            folder = self.publish(label)
            self.assertEqual(self.get("/"), label.encode())
            for name in TYPES:
                self.assertEqual(self.get(f"/{name}?verify=1"), (folder / name).read_bytes())
            self.assertEqual(self.get("/", method="HEAD"), b"")
            (folder / "save.json").write_text("confidential")
            for path in ("/save.json", "/art/", "/api/health", "/api/save", "/api/save/backup",
                         "/starter.sqlite3", "/data/private/flatspell.sqlite3", "/.git/HEAD", "/data/", "/logs/",
                         "/../current.json", "/%2e%2e/current.json", "/current.json"):
                self.assertNotIn(b"confidential", self.get(path, 404))
            self.get("/", 501, "POST")
            with patch.dict(TYPES, {"save.json": "application/json"}):
                self.get("/save.json", 404)
                self.get("/save.json", 404, "HEAD")
            with patch.object(share.PublicGame, "streams", share.BoundedSemaphore(0)):
                self.get("/flatspell_bg.wasm", 503)
            (folder / "index.html").write_text("changed")
            self.get("/", 503)


if __name__ == "__main__":
    main()
