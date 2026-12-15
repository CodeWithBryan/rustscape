# Vinesweeper (`world::vinesweeper`)

Scope: the pinned `content/minigame/vinesweeper` classes. They are:

- `Vinesweeper`: the listener class and its `VinesweeperMapArea` enter and leave. Its options are the portal with the Entrana check, the four signs, the holes' dig, flag and inspect, the spade and flag used on a hole, the rabbits' feed and the ogleroot used on them, and Winkin's and Blinkin's options. It also covers the reward shop 686 by every opcode.
- Its companion: `populateSeeds`, `dig` with its flood, `plantFlag`, `feedRabbit`, `sendPoints`, `scheduleNPCs`, `buy`, `sendUpdatedPoints`, and `VinesweeperTeleport` with its pulse.
- `VinesweeperNPC`: `handleTickActions` with the rabbits' and farmers' seed and flag handlers and their pulses, `farmerClear`, and `getMovementDestination`.
- `restoreOriginalHole`.
- The `BlinkinDialogueFile` and `WinkinDialogueFile`: every stage, the flag purchase, the spade, and the roots' amount prompt.

| original | here |
|---|---|
| `defineListeners` (its `on`/`onUseWith`/`on(IntType.SCENERY ...)` calls, in order) | `registrations`, `Registration`, `handle`, `spade_on_hole`, `flag_on_hole`, `root_on_rabbit`, `shop_button` |
| `VinesweeperMapArea.areaEnter`/`areaLeave` | `area_enter`, `area_leave` |
| `SEED_LOCS`, each NPC's `seedDestinations` | `Farm` (`seeds`, `destinations_of`) |
| the pulses submitted by the classes | `Pulse` values, run by the caller through `pulse` |
| `VinesweeperNPC.handleTickActions`, `getMovementDestination` | `npc_tick` (true when `super.handleTickActions()` follows), `movement_destination` (None for `super`'s) |
| `BlinkinDialogueFile`, `WinkinDialogueFile` | `dialogue` over `Chat`, `blinkin`, `winkin`, `roots_input` |

Every call outside the classes is a `Host` (or `Chat`) method named after the call.

## Rules for changes

- Run `cargo xtask vinesweeper-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::vinesweeper::`. Preserve the 146 cases.
- The corpus is built from fixed inputs:
  - The field is a 5x5 block of holes at chunk (2, 2) of region 6473.
  - `Collections.shuffle` (in `populateSeeds`) runs on a `java.util.Random` that each case seeds. The oracle sets it by reflection, so `generate.py` passes `--add-opens java.base/java.util=ALL-UNNAMED`. The replay's `Host::shuffle` is Collections.shuffle's own loop over `JavaRandom`.
- Keep the original's quirks:
  - `buy` takes a purchase only when the cost is `in 1 until points`. A purchase that costs exactly the player's points is refused with "You don't have enough points for that.".
  - `buy` checks the `vinesweeper:points` attribute but takes the cost from `/save:vinesweeper:points`. The adapters strip `/save:`, so the two name one attribute.
  - Winkin's flag purchase (stage 222) sets `stage = 22` and then `END_DIALOGUE`, so stage 22 is never reached.
  - The flag purchase charges `500 * (10 - flags)` coins and gives `10 - flags` flags. When the flags cannot be added, it refunds the coins.
  - `getMovementDestination` sorts the NPC's destinations by `getDistance(...).toInt()` (a stable sort) and walks to the first.
  - `handleTickActions` looks up its destination before checking the locks, then returns early when the NPC is movement- or interaction-locked. When it finds a destination, it removes it from every region NPC that is walking somewhere.
  - Prices and point sums use Java's int wrapping.
- The oracle's `Node.location` is private, so that the Kotlin `location` reads the declared location, as the live NPC's moving location would. The adapters are named in `generate.py`'s scope text.

## Not ported

- The live binding. `rs09-server --world` does not install Vinesweeper. The tool leprechaun's teleport to the farm (`live/items/leprechaun.rs`, `live/ported/tool_leprechaun_dialogue.rs`) stays refused by name. So there is no live_world scenario, and the minigame is covered by the library corpus only. The binding needs:
  - the MapArea zone over region 6473
  - a VinesweeperNPC tick and movement-destination hook for the rabbits and farmers (ids 7125-7130)
  - the pulses on the world pulse runner
  - the shop 686, the overlay 689 and varbit 4449
  - Winkin's and Blinkin's dialogue files with the amount prompt
  - `populateSeeds` at boot
- The corpus does not establish these:
  - the pulses' scheduling and the engine's NPC tick
  - walking and MovementPulse's path
  - the interfaces' contents and the client's overlay
  - the item definitions (declared in the cases)
