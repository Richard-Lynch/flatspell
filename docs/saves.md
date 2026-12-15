# Saving a run

Choose **New game** to begin. **Continue** resumes the campaign at its
last saved tick, including the leader, items, hearts, Buddy, enemies and
spells in flight, the current swing and each hero's spell timer. When
loading a save from before v0.1.9, the leader finishes any existing spell
timer and the follower starts ready. A defeat returns you to the last door when you continue.
Finishing the apartment changes Continue to **View ending**.

The game saves the first Bedroom checkpoint before the [opening](story.md).
If you stop during the scene, choose **Continue** to play or **Watch intro**
to watch from the beginning. The replay never writes to either save slot.

## Play a different room

![The room picker](rooms.png)

Open **Choose room** at the title or pause with **P**, **Escape** or **Start**
and open it there. Select a room with the pointer, A and D, arrows, D-pad
or stick. Confirm with **Enter**, **Space** or the bottom face button.
The room starts with fresh items and enemies. This is practice. You can
cross doors and retry without rewriting the campaign. Pause, choose
**Title screen**, then **Continue** to return to your last campaign.

**Watch replay** or **F8** starts the three-room demonstration. Press F8
again to take over in practice. The simulation pauses while you browse a menu.

## Save, back up and transfer

Campaign play saves on pause, retry, room changes, stars, recruiting Buddy,
victory, defeat and every two seconds of active play. **Pause before closing**
to keep the latest moment. A storage warning means progress is in memory.
Use **Export file** before leaving if that happens.

1. Pause and choose **Title screen**. Open **Save files**.
2. Choose **Make backup** to keep a separate recovery point. Ordinary
   autosaves leave it alone. **Restore backup** swaps that point with your
   current campaign after confirmation.
3. Choose **Export file**. Save the JSON somewhere you can find it. Browsers
   suggest `flatspell-save.json`. macOS uses the system file chooser. On
   Linux the chooser uses Zenity. Without Zenity you can copy the save from
   the directory below while the game is closed.
4. In the other app or browser choose **Save files → Import file**, select
   the JSON and check the room and loot shown before confirming. Cancel
   leaves your current run intact. A confirmed import or new game normally
   moves the replaced run to the backup slot, replacing the previous backup.
   Export an older backup first if you want to keep both. If either slot
   cannot be written, the menu reports the failure and keeps both runs.
   Export your progress before freeing space or checking permissions.
   Use one tab or game instance per save location.

Saves belong to the device and browser origin. A different port, a new
temporary share URL or a different browser profile has its own progress.
Private browsing or clearing site data can erase it. The two local files
or keys are separate from the game installation.

| Platform | Location |
| --- | --- |
| macOS | `~/Library/Application Support/Flatspell/save.json` and `backup.json` |
| Linux | `$XDG_DATA_HOME/flatspell/` or `~/.local/share/flatspell/`, same filenames |
| Browser | Local storage keys `flatspell.save` and `flatspell.save.backup` |

## Compatibility and checks

[Version 1](../game/src/save.rs) accepts at most 64 KiB of UTF-8 JSON.
An integrity check catches accidental changes. The reader separately checks
the version, room fingerprint, counters, bounds, movement, timestamps and
entity state before accepting a file. A change to a saved room's geometry,
patrols or pickup layout can require a migration. Preserve an export and
use the matching build to open it if necessary.

The native writer replaces files atomically. During a swap it stages the
previous run in `exchange.json` for recovery after an interruption.
The browser rolls back a failed second write synchronously. `FLATSPELL_SAVE_DIR` selects
an absolute test directory. `make test-app` uses an isolated folder,
relaunches the actual package and checks the saved tick. `make test-web`
uses a clean Chrome profile and verifies [both transfer directions](browser-test.md).
