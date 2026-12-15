"""The private, opt-in local server slot. No connection to the public tunnel."""
from pathlib import Path
import os
from secrets import token_hex
import sqlite3
import subprocess

from fastapi import APIRouter, Depends, HTTPException, Request, Response
from starlette.concurrency import run_in_threadpool

from deploy import DATA, current
from storage import database, seed

FOLDER = Path(os.environ.get("FLATSPELL_PRIVATE", DATA / "private"))
SAVES = FOLDER / "flatspell.sqlite3"
CHECKER = Path(os.environ.get("FLATSPELL_VALIDATOR", DATA / "validator/validate_save"))
LIMIT = 64 * 1024


def available(app, release=None):
    if not app.state.storage:
        return False
    try:
        if release is None:
            release = current(app.state.live)[0]
        return release.get("version") == app.state.storage
    except (ValueError, OSError, KeyError, TypeError):
        return False


def local_only(request: Request):
    # The custom header forces a preflight for cross-origin requests.
    # No CORS support. TrustedHostMiddleware restricts Host to loopback.
    if not available(request.app):
        raise HTTPException(503, "Local slot unavailable")
    headers = request.headers
    origin = headers.get("origin")
    if (headers.get("x-flatspell-request") != "local"
            or headers.get("sec-fetch-site", "same-origin") != "same-origin"
            or (origin is not None and origin != f"http://{headers['host']}")
            or (request.method == "PUT" and origin is None)):
        raise HTTPException(403, "Open the local game to manage saves")


router = APIRouter(prefix="/api/save", dependencies=[Depends(local_only)])


def ready():
    if not CHECKER.is_file() or not os.access(CHECKER, os.X_OK):
        raise RuntimeError("Build the game save validator before starting the local slot")
    version = subprocess.check_output([CHECKER, "--version"], timeout=3, text=True).strip()
    if not version:
        raise RuntimeError("Missing validator version")
    seed(SAVES)
    return version


def validate(raw):
    try:
        proc = subprocess.run([CHECKER], input=raw, stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL, timeout=3, check=False)
    except (OSError, subprocess.TimeoutExpired):
        raise HTTPException(503, "Cannot check saves right now") from None
    if proc.returncode == 2:
        raise HTTPException(422, "This save is incompatible or damaged")
    if proc.returncode or not 0 < len(proc.stdout) <= LIMIT:
        raise HTTPException(503, "Cannot check saves right now")
    return proc.stdout


def read(slot):
    try:
        with database(SAVES, "ro") as conn:
            item = conn.execute("SELECT revision, payload FROM saves WHERE slot=?", (slot,)).fetchone()
    except (sqlite3.Error, ValueError, OSError):
        raise HTTPException(503, "Storage unavailable") from None
    if not item:
        return Response(status_code=204)
    revision, raw = item
    return Response(validate(raw), headers={"ETag": f'"{revision}"'}, media_type="application/json")


@router.get("")
def current_slot():
    return read("current")


@router.get("/backup")
def previous_slot():
    return read("backup")


def save(raw, expected, first):
    payload = validate(raw)
    try:
        with database(SAVES) as conn, conn:
            conn.execute("BEGIN IMMEDIATE")
            row = conn.execute("SELECT revision, payload FROM saves WHERE slot='current'").fetchone()
            if (row is None and not first) or (row and expected != f'"{row[0]}"'):
                raise HTTPException(412, "Another player updated the slot. Review the new save first")
            if row:
                if row[1] == payload:
                    return Response(status_code=204, headers={"ETag": expected})
                # Preserve a working backup if the current slot has become unreadable.
                try:
                    previous = validate(row[1])
                except HTTPException as exc:
                    if exc.status_code == 422:
                        raise HTTPException(409, "Recover the previous save before replacing it") from None
                    raise
                # GET can expand an older layout in memory. Saving that
                # same progress must leave the existing backup untouched.
                if previous == payload:
                    return Response(status_code=204, headers={"ETag": expected})
                conn.execute("INSERT OR REPLACE INTO saves VALUES ('backup', ?, ?)", row)
            revision = token_hex(16)
            conn.execute("INSERT OR REPLACE INTO saves VALUES ('current', ?, ?)", (revision, payload))
            return Response(status_code=204, headers={"ETag": f'"{revision}"'})
    except (sqlite3.Error, ValueError, OSError):
        raise HTTPException(503, "No changes made. Storage unavailable") from None


@router.put("")
async def store(request: Request):
    headers = request.headers
    if headers.get("content-type", "").split(";", 1)[0].strip().lower() != "application/json":
        raise HTTPException(415)
    expected = headers.get("if-match")
    first = headers.get("if-none-match") == "*"
    if bool(expected) == first or (expected and "if-none-match" in headers):
        raise HTTPException(428, "Read the current save before replacing it")
    raw = bytearray()
    async for chunk in request.stream():
        if len(raw) + len(chunk) > LIMIT:
            raise HTTPException(413)
        raw.extend(chunk)
    return await run_in_threadpool(save, bytes(raw), expected, first)
