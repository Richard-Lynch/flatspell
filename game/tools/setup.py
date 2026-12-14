"""Manage a self-contained Rust installation without editing login or shell files."""
import hashlib
import os
import platform
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data"
BIN = DATA / "cargo/bin"
RUST = "1.100.1"
WEB = "wasm32-unknown-unknown"


def run(*cmd):
    subprocess.run(cmd, check=True, cwd=ROOT)


def version(exe):
    if not (BIN / exe).is_file():
        return ""
    result = subprocess.run([BIN / exe, "--version"], capture_output=True, text=True)
    return result.stdout.split()[1] if result.returncode == 0 else ""


def install():
    machine = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}[platform.machine()]
    os_id = {"Darwin": "apple-darwin", "Linux": "unknown-linux-gnu"}[platform.system()]
    url = f"https://static.rust-lang.org/rustup/dist/{machine}-{os_id}/rustup-init"
    installer = DATA / "rustup-init"
    fetch = ["curl", "--proto", "=https", "--tlsv1.2", "--retry", "3", "-fsSL"]
    run(*fetch, url, "-o", installer)
    expected = subprocess.check_output([*fetch, url + ".sha256"], text=True).split()[0]
    if hashlib.sha256(installer.read_bytes()).hexdigest() != expected:
        sys.exit("Rustup installer checksum mismatch")
    installer.chmod(0o700)
    run(installer, "-y", "--no-modify-path", "--default-toolchain", "none", "--profile", "minimal")


def setup():
    if not (BIN / "rustup").exists():
        install()
    if version("rustc") != RUST:
        run(BIN / "rustup", "toolchain", "install", RUST, "--profile", "minimal", "--no-self-update")
        run(BIN / "rustup", "default", RUST)
    run(BIN / "rustup", "component", "add", "rustfmt", "clippy")
    run(BIN / "rustup", "target", "add", WEB)
    run(BIN / "rustc", "--version")


def bindgen():
    packages = tomllib.loads((ROOT / "game/Cargo.lock").read_text())["package"]
    pin, = [p["version"] for p in packages if p["name"] == "wasm-bindgen"]
    if version("wasm-bindgen") != pin:
        run(BIN / "cargo", "install", "--locked", "--version", f"={pin}", "--bin",
            "wasm-bindgen", "wasm-bindgen-cli", "--target-dir", DATA / "tools-target")
    run(BIN / "wasm-bindgen", "--version")


if __name__ == "__main__":
    if os.getenv("CARGO_HOME") != str(BIN.parent) or os.getenv("RUSTUP_HOME") != str(DATA / "rustup"):
        sys.exit("Use make setup at the checkout root")
    {"rust": setup, "bindgen": bindgen}[sys.argv[1]]()
