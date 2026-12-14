"""Build or serve the standalone WebGL client. All runtime assets are local."""
import functools
import http.client
import http.server
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "data/site"
WASM = ROOT / "data/web-target/wasm32-unknown-unknown/web/flatspell.wasm"


def build():
    OUT.mkdir(exist_ok=True, parents=True)
    subprocess.run([
        "wasm-bindgen", "--target", "web", "--no-typescript", "--remove-name-section",
        "--out-dir", OUT, WASM
    ], check=True)
    # Log messages from embedded dependencies can include build-time source locations.
    home = Path.home()
    if home.parent.name in {"Users", "home"} and str(home).encode() in (OUT / "flatspell_bg.wasm").read_bytes():
        sys.exit("Rebuild the browser client with the home path remapped")
    subprocess.run(["node", "game/art/icon.mjs", "--html", "game/web/index.html", OUT / "index.html"],
                   cwd=ROOT, check=True)
    shutil.copyfile(ROOT / "game/assets/OFL.txt", OUT / "OFL.txt")
    print(f"WebGL build in {OUT}")


def probe():
    port = int(sys.argv[2]) if len(sys.argv) > 2 else 8040
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
    try:
        for name in ["index.html", "flatspell.js", "flatspell_bg.wasm", "OFL.txt"]:
            client.request("GET", "/" if name == "index.html" else "/" + name)
            response = client.getresponse()
            kind = response.getheader("Content-Type")
            if response.status != 200 or response.read() != (OUT / name).read_bytes():
                sys.exit(f"Missing or stale content for {name} on port {port}")
            if name.endswith(".wasm") and kind != "application/wasm":
                sys.exit(f"Wrong WebAssembly MIME type {kind}")
            print(f"{name} matches ({kind})")
    finally:
        client.close()


def serve():
    port = int(sys.argv[2]) if len(sys.argv) > 2 else 8040
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(OUT))
    with http.server.ThreadingHTTPServer(("127.0.0.1", port), handler) as server:
        print(f"Flatspell at http://127.0.0.1:{server.server_port}/", flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    {"build": build, "serve": serve, "probe": probe}[sys.argv[1]]()
