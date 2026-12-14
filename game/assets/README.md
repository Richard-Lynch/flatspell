# Artwork and credits

Run `make art` to render the [drawing scripts](../art). The current
[manifest](atlas.json) describes 36 sprite sheets and 15 background panels.
Each panel spans four numbered PNG files. Run `make art-export` to browse the
complete panels, SVGs and individual frames in `data/art/index.html`.
See [sprites](../../docs/sprites.md) and [scenery](../../docs/scenery.md).

Brush Buddy is a character from *Witch Hat Atelier* by Kamome Shirahama.
The [sprite poses](../art/buddy.mjs) were redrawn in code for this prototype
using supplied references, the [official character illustration](https://tongari-anime.com/character/detail/?chara=08)
and the [creator’s pose sheet](https://x.com/shirahamakamome/status/1793299494316147000).
Personal photos and reference artwork are excluded from the repository.

[Fredoka](https://github.com/google/fonts/tree/main/ofl/fredoka) is the variable
font used in the game. The included typeface is distributed under the
[SIL Open Font License 1.1](OFL.txt). Keep that notice with every build.

## Audio

*Half past midnight* is an original Flatspell score. Its [notes and instruments](../src/music.rs) were written for this game and use no third-party recordings or samples. The [13 effect recipes](../src/sound.rs) are original Flatspell synthesis code. Each sound is generated from these recipes without external samples. No separate licence is specified for the score, effects or their renders. [Playback and reproduction](../../docs/audio.md) cover both builds.
