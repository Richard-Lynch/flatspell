"""Summarise the native replay without touching the normal smoke captures."""
import json
import math
import platform
import re
import shutil
import struct
import sys


def display_scale():
    # The offscreen texture uses physical pixels. Record the host's primary
    # display scale separately for comparisons with a visible window.
    if sys.platform != "darwin":
        return None
    import ctypes as c

    cg = c.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
    cg.CGDisplayCopyDisplayMode.restype = c.c_void_p
    mode = c.c_void_p(cg.CGDisplayCopyDisplayMode(cg.CGMainDisplayID()))
    if not mode:
        return None
    try:
        points = cg.CGDisplayModeGetWidth(mode)
        return cg.CGDisplayModeGetPixelWidth(mode) / points if points else None
    finally:
        cg.CGDisplayModeRelease(mode)


def report(frames, output, size, labels, log, profile, requested):
    marker = re.search(r"FLATSPELL quality=(Full|Lite) max_dimension=\d+ atlas_max=\d+", log)
    if not marker:
        sys.exit(f"Missing quality marker in {output / 'run.log'}")
    quality = marker.group(1).lower()
    if requested != "auto" and requested != quality:
        sys.exit(f"Expected {requested} quality, got {marker.group()}")

    data = json.loads((frames / "timing.json").read_text())
    data.update({
        "build_profile": profile,
        "quality_requested": requested,
        "quality": quality,
        "quality_marker": marker.group(),
    })
    expected = tuple(map(int, size.split("x")))
    if tuple(data["size"]) != expected:
        sys.exit(f"Expected {size} render texture")
    for name in labels:
        frame = frames / f"native-{name}.png"
        with frame.open("rb") as stream:
            dimensions = struct.unpack(">II", stream.read(24)[16:24])
        if dimensions != expected or frame.stat().st_size < 20_000:
            sys.exit(f"Missing detail or incorrect size for {frame}")
        shutil.copyfile(frame, output / frame.name)

    adapter = next(("AdapterInfo" + line.split("AdapterInfo", 1)[1]
                    for line in log.splitlines() if "AdapterInfo" in line), "unknown")
    (output / "timing.json").write_text(json.dumps(data) + "\n")
    times = sorted(data.pop("frame_ms"))
    data.update({
        "adapter": adapter,
        "system": platform.platform(),
        "main_display_scale": display_scale(),
        "samples": len(times),
        "method": f"Offscreen {profile} replay, four ticks per render, 4 ms scheduler floor, including captures",
        "max_ms": times[-1],
        **{f"p{p}_ms": times[math.ceil(len(times) * p / 100) - 1] for p in (50, 95, 99)},
    })
    summary = json.dumps(data, indent=2)
    (output / "summary.json").write_text(summary + "\n")
    print(f"{output}\n{summary}", flush=True)
