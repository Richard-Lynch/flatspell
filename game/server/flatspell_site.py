"""Loopback game and art book. No user-controlled filesystem paths."""
from hashlib import file_digest, sha256
import os
from contextlib import asynccontextmanager, closing
import logging
import sqlite3
import subprocess
from pathlib import Path
import re
from time import sleep

from fastapi import FastAPI, HTTPException, Request, Response
from fastapi.responses import RedirectResponse, StreamingResponse
from starlette.background import BackgroundTask
from starlette.middleware.trustedhost import TrustedHostMiddleware

import artbook
import slots
from deploy import DATA, TYPES, current, regular


@asynccontextmanager
async def startup(app):
    app.state.live = LIVE
    try:
        app.state.storage = slots.ready()
    except (ValueError, OSError, RuntimeError, sqlite3.Error, subprocess.SubprocessError) as exc:
        logging.getLogger("uvicorn.error").warning(
            "Local slot unavailable (%s). Game and art book are active. Check docs/saves.md.",
            type(exc).__name__)
        app.state.storage = False
    yield


LIVE = Path(os.environ.get("FLATSPELL_LIVE", DATA / "live"))
app = FastAPI(lifespan=startup, title="Flatspell", docs_url=None, redoc_url=None, openapi_url=None)
app.include_router(slots.router)
app.add_middleware(TrustedHostMiddleware, allowed_hosts=["127.0.0.1", "localhost"], www_redirect=False)


@app.middleware("http")
async def headers(request: Request, call_next):
    result = await call_next(request)
    result.headers.update({
        "Cache-Control": "no-store",
        "X-Content-Type-Options": "nosniff",
        "X-Robots-Tag": "noindex",
        "Referrer-Policy": "no-referrer",
        "Content-Security-Policy": "frame-ancestors 'none'",
    })
    return result


def snapshot():
    # Docker Desktop can see the new pointer just before the referenced
    # directory is visible on its bind mount. Retry only the pointer lookup.
    # No fallback to stale content and no retry on a content hash mismatch.
    for delay in (0, .01, .02, .04, .08, .16, .32, .5):
        if delay:
            sleep(delay)
        try:
            release, folder = current(LIVE)
            if all(isinstance(release[k], dict) for k in ("web", "art")):
                return release, folder
        except (OSError, ValueError, KeyError, TypeError):
            continue
    raise HTTPException(503, "No verified local release")


@app.get("/api/health")
def health():
    info, folder = snapshot()
    try:
        # Readiness includes both entry points, without rehashing the entire game every five seconds.
        regular(folder / "flatspell_bg.wasm")
        book = artbook.path_for(folder, info)
        for key, path in (("web", folder / "index.html"), ("art", artbook.regular(book, "index.html"))):
            if sha256(regular(path).read_bytes()).hexdigest() != info[key]["index.html"]:
                raise ValueError()
    except (OSError, ValueError, TypeError, KeyError):
        raise HTTPException(503, "Release is incomplete") from None
    return {"commit": info["commit"], "art_files": len(info["art"]), "storage": slots.available(app, info)}


@app.api_route("/art", methods=["GET", "HEAD"])
def gallery():
    return RedirectResponse("/art/")


def chunks(stream):
    with closing(stream):
        yield from iter(lambda: stream.read(256 * 1024), b"")


@app.api_route("/{path:path}", methods=["GET", "HEAD"])
def content(request: Request, path: str):
    is_book = path.startswith("art/")
    name = path.removeprefix("art/") or "index.html"
    if is_book:
        if not re.fullmatch(r"(?:(?:actors|props)/)?[a-z][a-z0-9-]*\.(?:html|json|svg|png)", name):
            raise HTTPException(404)
        mime = artbook.TYPES[Path(name).suffix]
    elif name in TYPES:
        mime = TYPES[name]
    else:
        raise HTTPException(404)
    info, folder = snapshot()
    expected = info["art" if is_book else "web"].get(name)
    if not expected:
        raise HTTPException(404)
    headers = {
        "Content-Type": mime,
        "X-Flatspell-Commit": info["commit"],
    }
    if name == "index.html":
        # The same launcher is in the static ZIP. Only this server has both links.
        headers["Server-Timing"] = "flatspell-art" if is_book else "flatspell-art, flatspell-save"
    try:
        file = (artbook.regular(artbook.path_for(folder, info), name) if is_book
                else regular(folder / name))
        stream = file.open("rb")
        try:
            size = os.fstat(stream.fileno()).st_size
            headers["Content-Length"] = str(size)
            if size < 1024 * 1024 and request.method == "GET":
                body = stream.read()
                if sha256(body).hexdigest() != expected:
                    raise ValueError()
                stream.close()
                return Response(body, headers=headers)
            if file_digest(stream, "sha256").hexdigest() != expected:
                raise ValueError()
            if request.method == "HEAD":
                stream.close()
                return Response(headers=headers)
            # Keep the same verified descriptor and cap buffers on large assets.
            stream.seek(0)
            return StreamingResponse(chunks(stream), headers=headers, background=BackgroundTask(stream.close))
        except BaseException:
            stream.close()
            raise
    except (OSError, TypeError, ValueError):
        raise HTTPException(503, "File failed release verification") from None
