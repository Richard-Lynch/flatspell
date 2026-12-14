# Sound in Flatspell

## Listening

Start a game, practise a room or watch a replay. In a fresh browser tab,
use a key, click or tap to enable audio. If you started with a controller
and the tab is silent, click the canvas once. The game also runs without
an audio device.

| Control | Shortcut | Behaviour |
| --- | --- | --- |
| Music | M | Fades the theme out or in while the song keeps time |
| Effects | N | Sets the independent preference for [sound effects](https://github.com/Richard-Lynch/flatspell/issues/31) |
| Pause | Esc or P | Fades out, holds the score, then resumes from that position |

The title and pause menus both have a **Controls** page. Use left and right
to reach either switch, then press Enter or the bottom face button. You
can also click or tap the switches. Each device remembers the two choices
in `audio.json` alongside the native saves, or `flatspell.audio.v1` in this
site's local storage. If storage is unavailable the choices last until
you close the game. Save exports carry campaign progress only.

## Half past midnight

[The Rust score](../game/src/music.rs) is an original composition for this
game. The first four bars introduce a little falling bell figure. A higher
answer follows, the drums disappear for two bars and a borrowed minor chord
takes the tune home. At 120 beats per minute, sixteen bars of 4/4 take
32 seconds. The offbeats arrive slightly late for a gentle swing.

Run `make soundtrack` to hear exactly one pass. The
[exporter](../game/examples/soundtrack.rs) writes
`data/audio/half-past-midnight.wav` at 24 kHz in mono, with 16-bit PCM.
Both clients render the same score once to floating-point samples. Edit
the bass, keyboard voicing and melody in each `Bar` to change a phrase.
Pitches are MIDI note numbers. A zero in the melody means a rest.
Reverb tails wrap back to the beginning. The same percussion seed is used
on every run. No audio files need to be fetched or bundled separately.

The [native callback](../game/src/audio/native.rs) reads one buffer at the
device rate. Fractional position survives each callback and loop. The callback records its position in source samples. After a device
error, resume or unmute to open the default output at that position.
The [browser](../game/web/index.html) creates one looping source after activation
and suspends its clock on pause or when the tab is hidden. The simulation
only tells the player when the game is active. Retrying and changing rooms
reuse the same player.

## Verification

- `make test` checks the seam, headroom, resampling, fade and menu switches
  without a device.
- `make test-audio-device` takes about 35 seconds on a desktop with an
  output device. It checks the real callback across pause, retry, a room
  change, mute, a simulated stream loss, reopening and a loop. The last step of each callback replaces the
  signal with silence before sending it to the speakers.
- `make test-web` checks the actual gain output in Chrome, a frozen pause
  clock, preference recovery, one loop across rooms and the fallback when
  the browser has no audio API.
