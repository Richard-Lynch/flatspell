# Sound in Flatspell

## Listening

Start a game, practise a room or watch a replay. In a fresh browser tab,
use a key, click or tap to enable audio. If you started with a controller
and the tab is silent, click the canvas once. The game also runs without
an audio device.

| Control | Shortcut | Behaviour |
| --- | --- | --- |
| Music | M | Fades the theme out or in while the song keeps time |
| Effects | N | Silences current cues and switches future effects off or on |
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
and suspends its clock on pause or when the tab is hidden. Retrying and changing rooms reuse the same player.

## Sound effects

Run `make soundtrack` to export the theme, the 25 short clips below and
`data/audio/effects.wav`, a listening reel in table order. Each name maps
to its own WAV in the same folder. `gameplay.wav` mixes the first 12 seconds
of the F8 route with the score, using the exact tick times and a short fade
at the end of the excerpt. The [synthesiser](../game/src/sound.rs)
uses oscillators, filtered seeded noise and short envelopes. Change a
layer's start and duration in milliseconds, pitch range in hertz or gain.
The last number in each recipe sets the peak level for that cue.

| File | Trigger | Sound |
| --- | --- | --- |
| jump.wav | Leave the ground under your own power | Rising whistle |
| die.wav | Richie releases a D20 | Five tumbling clacks |
| missile.wav | Iulia releases a missile in either direction | Two glass sweeps |
| slam.wav | Hit the floor in a slam | Low thump with scattering grit |
| spring.wav | Bounce off a spring | Rubber twang |
| nug.wav | Pick up or recover a nug | Quiet high plink |
| star.wav | Collect a star | Rising three-note bell |
| heal.wav | Take a heart | Double heartbeat |
| treasure.wav | Pick up a chest or magnet | Four bright wooden notes |
| hurt.wav | Take damage | Falling buzz |
| unlock.wav | Collect the last star | Lock clicks, then a chord |
| swap.wav | Change leader | Crossing whistles |
| buddy.wav | Brush Buddy joins | A pair of squeaks |
| paint.wav | Richie sweeps orange paint | A brush stroke and two drops |
| ribbon.wav | Iulia swings her mint ribbon | A swish with a high glass flourish |
| strike.wav | A sweep connects | A short wooden pop |
| dieready.wav | Richie's die recharges | Two soft wooden notes |
| missileready.wav | Iulia's spell recharges | The same notes one octave higher on glass |
| squeak.wav | Nudge a rubber duck | A puff of air and a soft squeak |
| flutter.wav | Scatter a loose page into confetti | A snap and a fading paper rustle |
| bunnyalert.wav | A dust bunny winds up | Two quick foot stamps |
| mothalert.wav | A moth prepares to dodge | Three accelerating wingbeats |
| wispalert.wav | A wisp spots the leader | A descending glass note with an echo |
| drip.wav | Each of two warning drops | A short rising bubble and sink ring |
| pour.wav | The tap starts running | A brief rush of water and a splash |

The three warnings end the `effects.wav` sequence. Each plays once on
entering the warning pose. The [route guide](enemies.md) explains the
timing. The client adds the duck and page sounds when visitors react,
so the simulation-only `gameplay.wav` excerpt leaves those two out.

All clips and the score are original Flatspell project assets. They use
no external recordings, samples or instruments. There is no separate
audio licence. See the [asset notes](../game/assets/README.md#audio).

The [simulation](../game/src/sim.rs) reports actions as they happen. A
jump that cannot take off is silent. Holding cast gives one sound per
released projectile. You can hear the sweep even if it misses. Listen for
the extra pop on contact and a quiet rising pair of notes when a spell
is ready again. The final star triggers both a bell and a delayed
unlock chord. Waiting in the doorway or restoring a save adds no events.
The sprites, damage flash, star count and open door also show the result
when effects are off.

Each display update gathers events from all its fixed ticks. Both clients
mix up to 16 voices with the theme and soften loud peaks. At saturation
the oldest voice gives way. The native audio thread accepts the newest 12
pending cues per callback without a lock. Muting effects clears pending
and playing cues. Pausing stops the current effects, but a hit that ends
a run can finish ringing as the score stops. Sounds from a blocked
browser context are discarded so they cannot pile up on the next click.

## Verification

- `make test` checks the seam, headroom, resampling, fade and menu switches,
  event counts, sample generation, simultaneous cues and the two independent
  channels without a device.
- `make test-audio-device` takes about 35 seconds on a desktop with an
  output device. It checks the real callback across pause, retry, a room
  change, mute, a simulated stream loss, reopening and a loop. It then checks all 25 effects
  with music off. The last step of each callback replaces the
  signal with silence before sending it to the speakers.
- `make test-web` checks the actual gain output in Chrome, a frozen pause
  clock, preference recovery, keyboard actions, retry, three star pickups
  and one unlock per room. It also loads a one-heart run a single step
  from defeat at a reduced frame rate and checks the no-audio fallback.
  The [test meter](../game/art/check-audio.mjs) taps the final hit, danger
  warnings and Buddy’s single joining chirp on the browser’s audio thread.
  That lets the test detect the 330 ms chirp even if a Lounge screenshot
  blocks the main thread for longer than the analyser’s sample history.
  The [visitor comparison](visitors.md#reproduce-the-comparison)
  uses the same meter for a duck squeak and paper flutter. Each tap observes
  a single connected gain and has no speaker output.
