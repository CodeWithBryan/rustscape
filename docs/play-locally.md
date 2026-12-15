# Playing the native live world locally

One command starts the native server (`rs09-server --world`) and the visual
client, and logs you in to the world at the title screen. Windows with
PowerShell is the primary target. You need what [Build and check](../README.md#build-and-check)
lists, plus Python 3.10+ (the world folder is written by the world-trace
oracle's own Python code).

```powershell
pwsh tools/play.ps1
```

Log in at the title screen with any name and password. The world folder's
configuration has `persist_accounts = false` (accounts are kept in memory,
so any password works) and `noauth_default_admin = true`.

## What the script does

Each step is skipped when its result is already there, so later runs go
straight to the build check and start-up:

1. `cargo xtask bootstrap`: the pinned `reference/server` and
   `reference/client` partial clones (only when they are missing).
2. `cargo xtask cache-fetch`: the pinned cache into `assets/cache` (only
   when `main_file_cache.dat2` is missing).
3. `cargo xtask play-world`: the world folder `runs/play/world-data`, the
   pinned `Server/data` files and `worldprops/default.conf` with
   `enable_bots = false`. It calls `world_template` of
   `oracle/world-trace/generate.py` through `tools/play_world.py`, writing to
   its own folder; git fetches the `Server/data` blobs of the pinned commit
   into the partial clone. `--force` rewrites an existing folder. Every run
   sets the folder's `new_player_location` (see below).
4. `cargo build --release -p rs09-server -p rs09-client` (`-SkipBuild` skips
   it).
5. The server, in the background, with its log in `runs/play/server.log`:
   `rs09-server --world --cache assets/cache --saves runs/play/saves --data runs/play/world-data --tcp 127.0.0.1:43594`.
6. Once the port answers, the client in the foreground:
   `rs09-client --connect 127.0.0.1:43594 --cache assets/cache --world-keys runs/play/world-data/data/configs/xteas.json --mute`.
   Closing the client stops the server.

Options: `-Port N` (when 43594 is taken), `-Sound` (start with audio on;
by default the client gets `--mute`, which sets music, effects and ambient
sound to volume 0 and leaves the saved volumes as they are), `-KeepServer`
(leave the server running after the client closes), `-ServerOnly` or
`-NoClient` (no client window; Ctrl+C stops the server), `-LumbridgeStart`
(new characters start in Lumbridge instead of Tutorial Island), `-Data`, `-Saves`,
`-Cache`, `-Python PATH`.

The region keys matter: without them the client streams the title screen's
regions with no key and prints `JS5 length exceeds limit` and `negative JS5
length` for their locations. When `--world-keys` is not given the client now
reads `runs/player-session/xteas.json`, else
`runs/play/world-data/data/configs/xteas.json`.

## What is playable

[docs/live-world.md](live-world.md) lists what the native world runs, what it
answers by name without a port, and what it refuses. In short: walking,
other players, NPCs, combat, prayer, combat magic and three teleports, ground
items, equipment, banking at bankers, shops, trading, eating and drinking run;
quests and most content do not.

**New characters start on Tutorial Island** (`3094,3107,0`, the shipped
`new_player_location`), as the original does. `TutorialLoginCheck` loads
stage 0 two ticks after the login: the tabs are hidden, the progress bar
(371) shows and the character design (771) opens; it closes only once the
design is accepted. Only the way off the island is ported
(docs/tutorial-island.md): talk to **Skippy** (beside the start, in the
guide's house), take the skip, then talk to **Terrova** (the magic
instructor) and leave. The leave sets `tutorial:complete`, sends the
character to Lumbridge (`3233,3230,0`) with the starter pack (and 25 coins
in the bank) and lifts the original's 175-experience cap on every skill but
Hitpoints. The rest of the tutorial (the instructors' steps) is not ported:
a character that does not talk to Skippy stays at stage 0.

An existing character with any item (carried or banked) or a total level
over 33 that never finished the tutorial is marked complete at its next
login (`TutorialLoginCheck`), as in the original; any other one is put back
on the island at its stage. A character with the tutorial complete sees the
welcome screen (378) at login. `-LumbridgeStart` starts new characters in
Lumbridge (`3222,3218,0`) instead, through the same `new_player_location`
setting; they are still on the tutorial's rules there and the login check
loads their stage, so it is only useful with a save edited by hand.
`-TutorialStart` is accepted and is the default.

## Testing without playing

To check a change with no one at the keyboard, use the test-world kit
([test-world.md](test-world.md)): `cargo xtask test-world start` boots a
disposable world on a free port with its own saves, a script's `character`
seeds a save (location, items, skills; not on Tutorial Island) before login,
and the `agent_run` example drives it with the headless agent and prints
what the server sent as JSON. Test runs never open a window; a visual-client
check is a separate step, run with `--mute`.
