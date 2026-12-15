# Playing and measuring at 1080p

The simulation runs at 60 ticks per second. The camera shows 480 × 270 world units.
At 1920 × 1080 each unit spans four physical pixels. The cameras and pointer
share one centred 16:9 viewport. Black bars ignore clicks.

- **Mac and Linux** use the system display scale. A 960 × 540 window on a
  2× display starts with 1920 × 1080 pixels. Use **F11** to switch between
  a window and borderless full screen.
- **Browser** fills the available canvas at the device pixel ratio. You can
  keep playing at smaller sizes. At 2×, 960 × 540 CSS pixels give a 1080p
  drawing buffer.
- **Texture quality** defaults to Full when the device supports the largest
  sheet or panorama. For Lite use `?quality=lite` in the browser or launch
  the desktop build with `FLATSPELL_QUALITY=lite make run`. Use `full` to
  request full detail. Even an explicit request respects the device limit.
  The setting applies at startup and leaves saves alone.

## What changes

[Drawing settings](../game/art/quality.json) set the target, default profile,
source cell sizes, layout, anchors, portrait crop and padding. Each family
gets its own budget. A player cel went from 192 to 240 pixels across while
one room panorama went from 1440 × 405 to 3840 × 1080. Both render directly
from the [drawing code](../game/art/). Follow the [sprite guide](sprites.md)
after editing. In the art book, pause and choose **1:1 pixels** to inspect
the actual texture.

A two-pixel gutter repeats edge colours. The renderer keeps HUD corners
round by sizing their edges independently of their centres. Text uses three
physical glyph sizes. The drawing code keeps the original clip timing and
maps sprite feet, portraits and furniture back into simulation units.

The title keeps the first Bedroom panel. Opening the picker loads five
preview panels for the selected stage. The paused room stays visible behind
them. The opening preloads the Kitchen shot. Once a panel is out of view
and no menu needs it, the renderer releases the preview and material together.
For ten rooms this leaves nine fewer first panels on the title screen,
about 142 MiB of full-size RGBA pixels. Compressed assets stay in the build.

While playing, panels start loading half a screen away.
The renderer assembles each panel from lossless strips before uploading the
texture so a filter can sample across a strip boundary. Reversing direction
has a quarter-screen margin before eviction. Lite combines each 2 × 2 group
using alpha-weighted colour, halving each dimension. This saves texture
memory. It uses the same download and still decodes the originals.

## Before and after

Each pair shows 0.1.7 above 0.1.8. Open the image at full size for one
display pixel per captured pixel. The native action has the same tick,
position and inputs. Browser screenshots use real input and wall time,
so transient effects and idle poses may differ.

**Desktop · Lounge**

![Two native crops of the same airborne die and the Lounge window](detail-native.png)

**WebGL · Bedroom**

![Two WebGL crops of the first jump prompt and players](detail-web.png)

## Repeating the comparison

From a prepared checkout, run one command at a time. Each label has its own
folder in `logs/fidelity/`. Capture `before` before changing assets, then
repeat with `after`. Each rerun of a label replaces its captures.

```sh
make fidelity-native LABEL=before
make fidelity-web LABEL=before
make fidelity-native LABEL=after
make fidelity-web LABEL=after
make fidelity-compare
make fidelity-native LABEL=release-full FIDELITY_RELEASE=1
make fidelity-native LABEL=release-lite FIDELITY_RELEASE=1
make fidelity-web LABEL=lite
```

Use `FIDELITY_SITE=/absolute/path/to/site` to measure a previously built site
without recompiling. Chrome receives only the static game files, with all
other network requests blocked. For 0.1.7 we used the previous web artifact
and the old native sources with the capture probe added.

The [comparison](../game/art/fidelity-compare.mjs) requires both native
replays to win at both resolutions with matching action checkpoints. It
crops the two 1080p images directly. Pass `BEFORE` and `AFTER` to compare
different labels or `FIDELITY_DOCS=1` to refresh the two guide images.
Use [the browser test](browser-test.md) for the shorter CI regression
checks, including the second device scale and mouse navigation.

## Measurements for release 11

### Desktop

Apple M4 Pro, Metal, 16384-pixel device limit. Each row reports the median
of three release runs and the largest observed image footprint. Times are
in milliseconds. First is the first nonblank GPU readback, including engine
initialisation. The three 1080p readbacks were
4327, 267, 260 ms in 0.1.7, 4295, 384, 362 ms in Full and 322, 348, 348 ms in Lite.
The first run varied considerably. Treat those values as indicative.

| Build | Surface | First | Peak MiB | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0.1.7 | 1920 × 1080 | 267 | 110.4 | 4.87 | 5.75 | 9.63 |
| 0.1.8 Full | 1920 × 1080 | 384 | 220.4 | 4.95 | 5.77 | 10.70 |
| 0.1.8 Lite | 1920 × 1080 | 348 | 63.3 | 5.58 | 5.83 | 10.94 |
| 0.1.7 | 960 × 540 | 265 | 104.4 | 5.59 | 5.79 | 6.68 |
| 0.1.8 Full | 960 × 540 | 299 | 214.5 | 5.55 | 5.81 | 8.71 |
| 0.1.8 Lite | 960 × 540 | 285 | 57.4 | 5.38 | 5.82 | 7.95 |

Each input replay measured 1,477 offscreen render intervals with four
ticks per render, a 4 ms scheduler floor and screenshot work included.
The native probe samples resident image descriptors every 60 renders and
at the ends. These estimates include glyphs and the render target. They
exclude driver and render-pass memory. A brief spike can fall between
samples. Use these measurements to compare work per render.
They do not measure display FPS.

### Browser

Chrome 159, WebGL 2, SwiftShader software rendering, 8192-pixel texture
limit. Each row is a single local run. Initial files grew from 51.0 to
59.1 MiB, or about 20.5 to 28.8 MiB with gzip. The benchmark uses
uncompressed files and blocks outside network requests. These timings
exclude internet latency and depend on the computer.

| 1080p | Submit ms | Colour ms | Peak MiB | Replay intervals | p50 ms | p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.7 | 2435 | 4707 | 172.4 | 1334 | 66.7 | 100.0 |
| 0.1.8 Full | 2339 | 4246 | 276.3 | 1441 | 66.7 | 83.4 |
| 0.1.8 Lite | 2312 | 4240 | 119.1 | 1426 | 66.7 | 83.4 |

Submit is the first draw to the default framebuffer. Colour includes
waiting for the first verified title screenshot. The texture estimate
tracks WebGL allocations and deletes throughout menus, room visits and
a complete input replay. It excludes renderbuffers, the default framebuffer
and driver overhead. Browser and desktop estimates count different resources.

The table below covers 40 intervals in the Bedroom at each scale. Both
windows measured 960 × 540 CSS pixels. At 2× the physical content box,
drawing buffer and screenshot all measured 1920 × 1080.

| Build | 1× p50 ms | 1× p95 ms | 2× p50 ms | 2× p95 ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.7 | 16.7 | 33.4 | 66.7 | 66.8 |
| 0.1.8 Full | 16.7 | 33.4 | 66.7 | 66.7 |
| 0.1.8 Lite | 16.7 | 33.4 | 66.7 | 83.2 |

The test measures animation frames with actual WebGL draws, excluding
screenshots. Software rendering at 1080p fell well short of 60 rendered
frames per second in all three runs. Choose a smaller drawing surface
to reduce fill cost. Lite specifically helps texture memory pressure.
