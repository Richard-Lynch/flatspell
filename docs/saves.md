# Saving a run

Choose **New game** to begin. **Continue** resumes the campaign at its
last saved tick, including the leader, items, hearts, Buddy, enemies and
spells in flight, the current swing and each hero's spell timer. When
loading a save from before v0.1.9, the leader finishes any existing spell
timer and the follower starts ready. After defeat, Continue brings you
back to the latest raised flag in this room or the entry door.
Finishing the apartment changes Continue to **View ending**.

The game saves the first Bedroom checkpoint before the [opening](story.md).
If you stop during the scene, choose **Continue** to play or **Watch intro**
to watch from the beginning. The replay never writes to either save slot.

## Play a different room

![Choosing a room in Lucid Dream](rooms-dream.png)

Open **Choose room** at the title or pause with **P**, **Escape** or **Start**
and open it there. Use **Switch** at the top to change between After Dark and
Lucid Dream. The picker starts on your current stage. Each card pairs the
physical room with its dream name. For example, **2·1 Bedroom** is Clockwork.
Select a room with the pointer, WASD, arrows, D-pad
or stick. Confirm with **Enter**, **Space** or the bottom face button.
The room starts with fresh items and enemies. This is practice. You can
cross doors and retry without rewriting the campaign. Pause, choose
**Title screen**, then **Continue** to return to your last campaign.

**Watch replay** or **F8** starts the ten-room demonstration. Hold **Shift**
to play it at four times normal speed. Press F8 again to take over in practice.
The simulation pauses while you browse a menu.

## Save, back up and transfer

Campaign play saves on pause, retry, room changes, stars, chests, recruiting Buddy,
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

Starting with v0.1.16, the reader recognises the three original floor
layouts. It validates the old run first, then adds only the extra platforms
and treasure. The first normal save records the new layout. If a shelf
blocks an enemy's planned flight, it rests before replanning. A flyer
caught inside a new shelf rests at its own spawn. All other enemies keep
their plans. New runs resume exactly, even in a jump above a flag.

From v0.1.17, a [completed Kitchen run](../game/tests/fixtures/kitchen-0.1.16.json)
opens at the Bathroom door. The reader checks the old victory before carrying
the leader, Buddy, tuning and nugs through. A run still in the Kitchen stays
there. The Balcony uses the saved room clock to put the planters under
your feet. Changing a swing changes that room’s layout fingerprint.

From v0.1.18, a [completed Balcony run](../game/tests/fixtures/balcony-0.1.17.json)
continues at the start of Clockwork in Lucid Dream. An unfinished visit
to the Balcony stays where you left it. The last door is now in Orbit.

Opening a pre-upgrade file leaves the original bytes in storage. Choosing
New game straight away moves those same bytes to the backup slot after
confirmation. [A replay snapshot from v0.1.15](../game/tests/fixtures/lounge-0.1.15.json)
exercises this transition without using anyone’s real campaign.

The native writer replaces files atomically. During a swap it stages the
previous run in `exchange.json` for recovery after an interruption.
The browser rolls back a failed second write synchronously. `FLATSPELL_SAVE_DIR` selects
an absolute test directory. `make test-app` uses an isolated folder,
relaunches the actual package and checks the saved tick. `make test-web`
uses a clean Chrome profile and verifies [both transfer directions](browser-test.md).

## Optional local server save

Open [the installed game](http://127.0.0.1:8040/) and choose **Save files →
Local server**. The slot belongs to this computer. People with access to
its local server can read it and replace it. Only use it on a trusted machine.

- **Save to server** copies your current browser campaign to the empty slot.
  To replace an existing run, review its details and confirm. The previous
  server save becomes the server backup. Uploading the same progress
  preserves both slots and their revisions, even when the reader has
  upgraded an old layout in memory.
- **Load save** or **Load backup** brings up the usual import confirmation.
  Check the room and progress, then choose **Import** or **Cancel**.
  Loading leaves the two server copies alone. A fresh browser on the same
  computer can use these buttons without starting a new run.
- Browser autosaves stay in the current profile. Saving to the server
  is always explicit. A network error or a second browser saving first
  leaves your browser run intact. Reopen the panel to see the latest copy.
  The standalone ZIP and temporary link do not offer the server slot.
- For a Mac app save, use the regular file export and import actions to
  transfer it to the browser, then choose **Save to server**.

![Choosing a local save or its backup](web-local-slot.png)

### Local API

Both container and host serve this API on loopback. The default origin
is `http://127.0.0.1:8040`. Each request needs `X-Flatspell-Request: local`.
Use same-origin requests with no cross-origin permissions. PUT also requires
the exact page origin and `Content-Type: application/json`. The API sends
`Cache-Control: no-store`. These checks limit browser access. They do not
authenticate local users.

| Request | Response |
| --- | --- |
| `GET /api/save` | Raw save JSON and a quoted ETag, or 204 when empty |
| `GET /api/save/backup` | The preceding distinct snapshot with its own ETag, or 204 |
| `PUT /api/save` | Supply the UTF-8 save as the body and receive 204 and its ETag |

For the first write, send `If-None-Match: *`. For a replacement, send the
current quoted revision in `If-Match`. Missing preconditions return 428.
A stale revision returns 412. Fetch the current version and have the player
review it again. SQLite checks the revision and rotates both saves together
inside a single write transaction.

The server accepts at most 65,536 bytes. It rejects oversized requests
with 413, non-JSON media types with 415, and damaged or incompatible runs
with 422. It uses the same [Rust save reader](../game/src/save.rs) as
both games through a [small validator](../game/examples/validate_save.rs).
Send the exported bytes directly. Re-encoding numbers can change a save.
An unreadable current copy blocks rotation with 409 to protect its backup.
Each copy remains independently loadable if the other is damaged. The
local browser can still export a recovered snapshot. An unavailable
database or a mismatched validator gives 503. Browser autosaves still work.

### Creating, preserving and updating the database

[The schema](../game/server/schema.sql) and [starter database](../game/server/starter.sqlite3)
belong in Git. The starter contains the schema revision and a slot label.
Run `make db-seed test-seed` to reproduce and check it after editing the schema.
The checks compare the schema and rows across SQLite versions, verify an empty
save table and compare every byte except SQLite’s own build number in the header.

On first start the server copies this empty starter to
`data/private/flatspell.sqlite3`. Docker mounts that same private directory.
This directory sits outside the served release. It survives redeploys,
container replacement and normal server restarts. Keep the database and any
journal files together. Never commit a working copy or add it to an export.

Before changing the schema, export the runs you want to keep and stop the
local server. Back up the **whole** private directory. Introduce an explicit
migration and tests for the prior revision before deploying a schema change.
Unknown versions and corrupt files are preserved. The server leaves the slot
offline and continues serving the game and art book. To start fresh deliberately,
move the existing private folder to a safe location while the server is stopped,
then restart and import your exported progress. Keep the old copy until verified.

`make test-service` and `make test-container` use isolated copies. They check
the API, conflict handling, interrupted writes, restarts, partial recovery,
version mismatches, browser confirmation and the original
starter file without touching the installed slot.
